#![no_std]
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, token, Address, Env, Map, String, Symbol,
    Vec,
};

/// Pulse: Conditional settlement & milestone escrow on Soroban.
///
/// Create an agreement, fund it with USDC (or any SEP-41 token), and release
/// funds only when predefined conditions / milestones are marked complete by
/// an authorized resolver (or by mutual agreement).
///
/// Designed for:
/// - Freelance / service milestones
/// - Supply-chain step payments
/// - Simple prediction / event contracts
/// - Any flow where money should move only after proof or consensus

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Status {
    Open,
    Funded,
    PartiallyReleased,
    Completed,
    Cancelled,
    Disputed,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Milestone {
    pub id: u32,
    pub description: String,
    pub amount: i128,
    pub released: bool,
}

#[contracttype]
#[derive(Clone)]
pub struct Agreement {
    pub id: u64,
    pub creator: Address,
    pub beneficiary: Address,
    pub resolver: Address, // can be the same as creator or a third party
    pub token: Address,
    pub total_amount: i128,
    pub released_amount: i128,
    pub status: Status,
    pub milestones: Vec<Milestone>,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    NextId,
    Agreement(u64),
    Admin,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    NotFound = 1,
    NotCreator = 2,
    NotResolver = 3,
    NotBeneficiary = 4,
    InvalidAmount = 5,
    WrongStatus = 6,
    MilestoneNotFound = 7,
    AlreadyReleased = 8,
    InsufficientRemaining = 9,
    Unauthorized = 10,
}

#[contract]
pub struct Pulse;

#[contractimpl]
impl Pulse {
    pub fn initialize(env: Env, admin: Address) {
        admin.require_auth();
        if env.storage().instance().has(&DataKey::Admin) {
            panic_with_error!(&env, Error::Unauthorized);
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::NextId, &0u64);
        env.storage().instance().extend_ttl(100, 100);
    }

    /// Create a new agreement. Creator becomes the default resolver unless overridden later.
    pub fn create_agreement(
        env: Env,
        creator: Address,
        beneficiary: Address,
        token: Address,
        total_amount: i128,
        milestones: Vec<Milestone>,
    ) -> u64 {
        creator.require_auth();

        if total_amount <= 0 {
            panic_with_error!(&env, Error::InvalidAmount);
        }

        let mut sum = 0i128;
        for m in milestones.iter() {
            if m.amount <= 0 {
                panic_with_error!(&env, Error::InvalidAmount);
            }
            sum += m.amount;
        }
        if sum != total_amount {
            panic_with_error!(&env, Error::InvalidAmount);
        }

        let id: u64 = env.storage().instance().get(&DataKey::NextId).unwrap_or(0);
        env.storage().instance().set(&DataKey::NextId, &(id + 1));

        let agreement = Agreement {
            id,
            creator: creator.clone(),
            beneficiary,
            resolver: creator.clone(), // default; can be changed by creator
            token,
            total_amount,
            released_amount: 0,
            status: Status::Open,
            milestones,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Agreement(id), &agreement);

        env.events()
            .publish((Symbol::new(&env, "agreement_created"), id), creator);

        id
    }

    /// Fund an open agreement. Anyone can fund (typically the creator or a payer).
    pub fn fund(env: Env, from: Address, agreement_id: u64) {
        from.require_auth();

        let mut agreement = Self::load(&env, agreement_id);
        if agreement.status != Status::Open {
            panic_with_error!(&env, Error::WrongStatus);
        }

        let token_client = token::Client::new(&env, &agreement.token);
        token_client.transfer(
            &from,
            &env.current_contract_address(),
            &agreement.total_amount,
        );

        agreement.status = Status::Funded;
        env.storage()
            .persistent()
            .set(&DataKey::Agreement(agreement_id), &agreement);

        env.events().publish(
            (Symbol::new(&env, "funded"), agreement_id),
            agreement.total_amount,
        );
    }

    /// Resolver marks a milestone as complete and releases its amount to the beneficiary.
    pub fn release_milestone(env: Env, resolver: Address, agreement_id: u64, milestone_id: u32) {
        resolver.require_auth();

        let mut agreement = Self::load(&env, agreement_id);

        if resolver != agreement.resolver {
            panic_with_error!(&env, Error::NotResolver);
        }
        if agreement.status != Status::Funded && agreement.status != Status::PartiallyReleased {
            panic_with_error!(&env, Error::WrongStatus);
        }

        let mut found = false;
        let mut release_amount = 0i128;
        let mut new_milestones = Vec::new(&env);

        for m in agreement.milestones.iter() {
            if m.id == milestone_id {
                if m.released {
                    panic_with_error!(&env, Error::AlreadyReleased);
                }
                found = true;
                release_amount = m.amount;
                new_milestones.push_back(Milestone {
                    id: m.id,
                    description: m.description.clone(),
                    amount: m.amount,
                    released: true,
                });
            } else {
                new_milestones.push_back(m.clone());
            }
        }

        if !found {
            panic_with_error!(&env, Error::MilestoneNotFound);
        }

        let token_client = token::Client::new(&env, &agreement.token);
        token_client.transfer(
            &env.current_contract_address(),
            &agreement.beneficiary,
            &release_amount,
        );

        agreement.released_amount += release_amount;
        agreement.milestones = new_milestones;

        if agreement.released_amount >= agreement.total_amount {
            agreement.status = Status::Completed;
        } else {
            agreement.status = Status::PartiallyReleased;
        }

        env.storage()
            .persistent()
            .set(&DataKey::Agreement(agreement_id), &agreement);

        env.events().publish(
            (Symbol::new(&env, "milestone_released"), agreement_id, milestone_id),
            release_amount,
        );
    }

    /// Mutual cancel: both creator and beneficiary agree to unwind (only while not fully completed).
    pub fn cancel(env: Env, creator: Address, beneficiary: Address, agreement_id: u64) {
        creator.require_auth();
        beneficiary.require_auth();

        let mut agreement = Self::load(&env, agreement_id);

        if creator != agreement.creator || beneficiary != agreement.beneficiary {
            panic_with_error!(&env, Error::Unauthorized);
        }
        if agreement.status == Status::Completed || agreement.status == Status::Cancelled {
            panic_with_error!(&env, Error::WrongStatus);
        }

        let remaining = agreement.total_amount - agreement.released_amount;
        if remaining > 0 && (agreement.status == Status::Funded || agreement.status == Status::PartiallyReleased) {
            // Refund remaining to creator (simple model; can be made more flexible later)
            let token_client = token::Client::new(&env, &agreement.token);
            token_client.transfer(
                &env.current_contract_address(),
                &agreement.creator,
                &remaining,
            );
        }

        agreement.status = Status::Cancelled;
        env.storage()
            .persistent()
            .set(&DataKey::Agreement(agreement_id), &agreement);

        env.events()
            .publish((Symbol::new(&env, "cancelled"), agreement_id), remaining);
    }

    // -------- Views --------

    pub fn get_agreement(env: Env, agreement_id: u64) -> Agreement {
        Self::load(&env, agreement_id)
    }

    pub fn next_id(env: Env) -> u64 {
        env.storage().instance().get(&DataKey::NextId).unwrap_or(0)
    }

    // -------- Internal --------

    fn load(env: &Env, id: u64) -> Agreement {
        env.storage()
            .persistent()
            .get(&DataKey::Agreement(id))
            .unwrap_or_else(|| panic_with_error!(env, Error::NotFound))
    }
}

use soroban_sdk::panic_with_error;
#[cfg(test)]
mod test;


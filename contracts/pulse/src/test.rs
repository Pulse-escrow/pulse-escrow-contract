#![cfg(test)]

use super::*;
use soroban_sdk::{
    testutils::Address as _,
    Address, Env, String, Vec,
};

fn setup() -> (Env, Address, Address, Address, Address) {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(Pulse, ());
    let admin = Address::generate(&env);
    let creator = Address::generate(&env);
    let beneficiary = Address::generate(&env);
    let token = env.register_stellar_asset_contract_v2(admin.clone());

    let client = PulseClient::new(&env, &contract_id);
    client.initialize(&admin);

    // Fund creator with tokens
    let token_client = token::StellarAssetClient::new(&env, &token.address());
    token_client.mint(&creator, &10_000_0000000i128);

    (env, contract_id, creator, beneficiary, token.address())
}

fn make_milestones(env: &Env) -> Vec<Milestone> {
    let mut ms = Vec::new(env);
    ms.push_back(Milestone {
        id: 1,
        description: String::from_str(env, "Design delivery"),
        amount: 300_0000000,
        released: false,
    });
    ms.push_back(Milestone {
        id: 2,
        description: String::from_str(env, "Final delivery"),
        amount: 700_0000000,
        released: false,
    });
    ms
}

#[test]
fn test_create_and_fund() {
    let (env, contract_id, creator, beneficiary, token) = setup();
    let client = PulseClient::new(&env, &contract_id);

    let milestones = make_milestones(&env);
    let id = client.create_agreement(
        &creator,
        &beneficiary,
        &token,
        &1000_0000000i128,
        &milestones,
    );

    assert_eq!(id, 0);
    let ag = client.get_agreement(&id);
    assert_eq!(ag.status, Status::Open);
    assert_eq!(ag.total_amount, 1000_0000000);

    client.fund(&creator, &id);
    let ag = client.get_agreement(&id);
    assert_eq!(ag.status, Status::Funded);
}

#[test]
fn test_release_milestone() {
    let (env, contract_id, creator, beneficiary, token) = setup();
    let client = PulseClient::new(&env, &contract_id);

    let milestones = make_milestones(&env);
    let id = client.create_agreement(
        &creator,
        &beneficiary,
        &token,
        &1000_0000000i128,
        &milestones,
    );
    client.fund(&creator, &id);

    // Creator is default resolver
    client.release_milestone(&creator, &id, &1u32);
    let ag = client.get_agreement(&id);
    assert_eq!(ag.status, Status::PartiallyReleased);
    assert_eq!(ag.released_amount, 300_0000000);

    client.release_milestone(&creator, &id, &2u32);
    let ag = client.get_agreement(&id);
    assert_eq!(ag.status, Status::Completed);
    assert_eq!(ag.released_amount, 1000_0000000);
}

#[test]
#[should_panic(expected = "Error(Contract, #8)")]
fn test_double_release_panics() {
    let (env, contract_id, creator, beneficiary, token) = setup();
    let client = PulseClient::new(&env, &contract_id);

    let milestones = make_milestones(&env);
    let id = client.create_agreement(
        &creator,
        &beneficiary,
        &token,
        &1000_0000000i128,
        &milestones,
    );
    client.fund(&creator, &id);
    client.release_milestone(&creator, &id, &1u32);
    client.release_milestone(&creator, &id, &1u32); // should panic
}

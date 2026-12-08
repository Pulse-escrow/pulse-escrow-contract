# Pulse Escrow: Contracts

**Programmable, milestone-based escrow for Stellar. Money moves only when work is done.**

Pulse Escrow turns a payment promise into code. A client locks funds once, the contract holds them, and each milestone pays out only when it is approved. No middleman holds the money, no invoice chasing, no "I'll pay you next week". Every step is on-chain, auditable and enforced by Soroban.

This repository holds the smart contracts that power it.

## Why Pulse Escrow

- **Freelancers get certainty.** Funds are locked before work starts, so the money is provably there.
- **Clients get control.** Nothing is released until a milestone is approved.
- **Disputes have a path.** Arbiters, weighted voting and an insurance fund replace "my word against yours".
- **Built for Stellar.** Low fees and fast finality make per-milestone payments practical, even for small amounts.

## What's inside

| Contract | Path | What it does | Status |
|----------|------|--------------|--------|
| **Pulse** | `contracts/pulse` | Lean milestone escrow: create an agreement, fund it, release milestone by milestone, or mutually cancel | Builds, tests pass |
| **Escrow Extensions** | `contracts/escrow_extensions` | Batch escrow creation, protocol fees, staked dispute voting with slashing, arbiter finality, timelocked upgrades | Builds, 40 tests pass |
| **Governance** | `contracts/governance` | Token-weighted proposals, quorum, timelocked execution, fund allocation | Builds |
| **Insurance Fund** | `contracts/insurance_contract` | Community insurance pool: contributions, claims, governor votes, capped payouts | Builds |
| **Shared** | `contracts/shared` | Common constants and auth helpers | Builds |
| **Trust Escrow** | `contracts/escrow_contract` | Full-featured escrow: arbiters, oracles, multisig, reputation, recurring payments, NFTs | Being refactored (see Roadmap) |

## How Pulse works

```
 Creator            Pulse contract              Beneficiary
    |  create_agreement  |                           |
    |------------------->|                           |
    |  fund (lock total) |                           |
    |------------------->|  holds funds              |
    |                    |                           |
 Resolver: release_milestone(1) -----> pays milestone 1
 Resolver: release_milestone(2) -----> pays milestone 2
    |                    |  all paid: Completed      |
```

| Function | Who calls it | What happens |
|----------|--------------|--------------|
| `initialize` | Admin | One-time setup |
| `create_agreement` | Creator | Defines beneficiary, resolver, token, total and milestones |
| `fund` | Payer | Locks the full amount in the contract |
| `release_milestone` | Resolver | Pays one milestone to the beneficiary |
| `cancel` | Creator and beneficiary together | Mutually unwinds and returns what is left |
| `get_agreement` | Anyone | Reads the agreement state |

Safety rules enforced on-chain:

1. A milestone can be released once, never twice.
2. Only the named resolver can release.
3. Funds cannot leave the contract except to the beneficiary or, on mutual cancel, back to the creator.
4. Overflow checks are on in release builds.

## Quick start

Prerequisites: Rust (stable) with the `wasm32-unknown-unknown` target, and [stellar-cli](https://developers.stellar.org/docs/tools/cli).

```bash
git clone https://github.com/Pulse-escrow/pulse-escrow-contract
cd pulse-escrow-contract

# Run tests
cargo test -p pulse
cargo test -p stellar-trust-escrow-extensions

# Build wasm
stellar contract build
```

`Cargo.lock` is committed on purpose: the `soroban-sdk` 21 crates need its pinned dependency versions.

## Deploy to testnet

```bash
stellar keys generate deployer --network testnet --fund
SOURCE=deployer ./scripts/deploy.sh
```

The script builds, deploys and prints the contract ID. Paste it into the frontend's `.env.local`.

## Roadmap

- [x] Pulse milestone escrow with tests
- [x] Dispute arbitration with staked voting and slashing
- [x] Governance and insurance fund contracts
- [ ] Split the Trust Escrow `DataKey` enum (64 variants, Soroban allows 50) so the full contract builds
- [ ] Deadlines and auto-refund for Pulse milestones
- [ ] Partial milestone releases
- [ ] Testnet deployment with published contract IDs
- [ ] Independent security review

Open work is tracked in [Issues](https://github.com/Pulse-escrow/pulse-escrow-contract/issues). Many are good first issues.

## Ecosystem

| Repo | What |
|------|------|
| [pulse-escrow-contract](https://github.com/Pulse-escrow/pulse-escrow-contract) | Soroban contracts (you are here) |
| [pulse-escrow-frontend](https://github.com/Pulse-escrow/pulse-escrow-frontend) | Next.js dashboards with Freighter wallet |
| [pulse-escrow-docs](https://github.com/Pulse-escrow/pulse-escrow-docs) | Architecture, security model, guides |

## Contributing

Pick an issue, comment that you are on it, and open a PR. Run `cargo test` and `cargo fmt` before you push. See the [contributing guide](https://github.com/Pulse-escrow/pulse-escrow-docs/blob/main/pulse/CONTRIBUTING.md).

## License

MIT. See [LICENSE](./LICENSE).

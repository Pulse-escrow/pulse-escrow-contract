# Pulse Escrow: Contracts

Soroban smart contracts for Pulse Escrow on Stellar.

| Crate | Path | What it does |
|-------|------|--------------|
| `pulse` | `contracts/pulse` | Milestone escrow: create, fund, release per milestone, mutual cancel |
| `stellar-trust-escrow-contract` | `contracts/escrow_contract` | Full milestone escrow with arbiters, disputes, oracles and reputation |
| `stellar-trust-escrow-extensions` | `contracts/escrow_extensions` | Batch creation, protocol fees, dispute arbitration, proxy upgrades |
| `stellar-trust-governance` | `contracts/governance` | Proposals, voting and timelocked execution |
| `stellar-trust-insurance-contract` | `contracts/insurance_contract` | Insurance fund with claims and governor voting |
| `stellar-trust-shared` | `contracts/shared` | Shared constants and auth helpers |

## Build and test

```bash
cargo test -p pulse
stellar contract build
```

`Cargo.lock` is committed on purpose: the `soroban-sdk` 21 crates need the pinned dependency versions to compile.

## Status

- `pulse`, `stellar-trust-shared`, `stellar-trust-governance` and `stellar-trust-insurance-contract` build.
- `stellar-trust-escrow-contract` and `stellar-trust-escrow-extensions` do not build yet; fixing them is tracked as open work.

## Deploy (testnet)

```bash
./scripts/deploy.sh
```

## Related repositories

- Frontend: [pulse-escrow-frontend](https://github.com/Pulse-escrow/pulse-escrow-frontend)
- Docs: [pulse-escrow-docs](https://github.com/Pulse-escrow/pulse-escrow-docs)

## License

MIT

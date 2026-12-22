# UNIRUST

UNIRUST is a new PoS blockchain/wallet project (new chain, not Unify mainnet).

## Status

**Option 2 (Rust path) started using the existing Unify Rust port as base.**

- `rust/` = Rust codebase copied from `unify-wallet/rust-testing` (Unify-derived differential/port code) + new `unirust_params` module with UNIRUST chain/genesis constants. **Compiles (`cargo check --lib`).**
- `cpp-source/` = C++ Unify-derived reference node used to mine/finalize the draft UNIRUST genesis and smoke-test startup.
- Rust consensus/network/wallet/staking are **not switched to UNIRUST yet** (most modules/tests are still Unify-oriented).

## Draft chain decisions

- Name: **UNIRUST**
- Ticker: **UNIR**
- Supply: **21,000,000 UNIR** (fixed draft)
- Premine: **420,000 UNIR (2%)**
- Premine address (draft owner): `VZHv7aNFw98nxvAYNGpqDR5uiRiGWDUc3u`
- Consensus: **PoS from block 1** (bootstrap rules required)
- Block time: 60s
- Stake min age: 8h (bootstrap window exception planned)

## Genesis (draft, scrypt-PoW mined)

- Hash: `b7bf6e20170b6336b9fa347d4b8e267bcda001e05a1833c8a6b27a13751adaad`
- Merkle root: `8c82f5eae83375df08d7bab4f57e1a2960fe3a372b025a104f08c75ad98894c8`
- Nonce: `306628`
- Time: `1766448000` (2026-12-22 00:00:00 UTC)
- Message: `UNIRUST 2026-12-22 PoS from block 1`

## Docs

- [Draft chain spec](docs/spec-draft.md)
- [Launch plan](docs/launch-plan.md)
- [Genesis/premine plan](docs/genesis-plan.md)
- [Airdrop claim policy (draft)](docs/airdrop-claims.md)

## Next steps (Rust path)

1. Re-parameterize Rust port for UNIRUST (magic/ports/address prefixes/genesis/checkpoints/supply)
2. Replace Unify genesis/checkpoint assumptions with UNIRUST genesis
3. Implement/port PoS-from-block-1 bootstrap consensus rules
4. Implement P2P sync, wallet, staking, RPC
5. Private 2-node testnet, then public testnet

# UNIRUST

UNIRUST is a new PoS blockchain/wallet project (new chain, not Unify mainnet).

## Status

**Option 2 selected: Rust implementation path (in progress).**

- `crates/` = Rust workspace (real starting point, currently scaffold/core primitives only)
- `cpp-source/` = forked C++ Unify-derived reference node used to mine/finalize the draft genesis and validate early chain params
- Consensus/network/wallet/staking are **not implemented in Rust yet**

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

1. Implement consensus-accurate serialization/hashing (tx/block/merkle/scrypt PoW header hash)
2. Port PoS kernel + block validation rules (including block-1 bootstrap)
3. Implement chainstate/storage + P2P sync
4. Implement wallet (keys, UTXOs, staking, RPC)
5. Private 2-node testnet, then public testnet

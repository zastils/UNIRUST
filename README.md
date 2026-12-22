# UNIRUST

Experimental Rust PoS blockchain/wallet (new chain, block 1 PoS bootstrap).

## Status

Early scaffold only. Consensus/network/wallet are not implemented yet.

## Draft decisions

- Name: **UNIRUST**
- Ticker: **UNIR**
- Consensus: **Proof-of-Stake (PoS)**
- Launch: **PoS from block 1** (bootstrap rules required)
- Owner premine: **2%** (disclosed, vesting recommended)

## Docs

- [Draft chain spec](docs/spec-draft.md)
- [Launch plan](docs/launch-plan.md)
- [Genesis/premine plan](docs/genesis-plan.md)
- [Airdrop claim policy (draft)](docs/airdrop-claims.md)

## Next implementation steps

1. Freeze chain parameters and supply model
2. Generate genesis with 2% premine outputs
3. Implement consensus/bootstrap rules
4. Implement P2P node + wallet + staking
5. Run private/public testnet

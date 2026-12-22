# UNIRUST

Experimental Rust PoS blockchain/wallet (new chain, block 1 PoS bootstrap).

## Status

Early scaffold only. Consensus/network/wallet are not implemented yet.

## Proposed launch parameters (draft)

- Name: UNIRUST
- Ticker: UNIR
- Consensus: Proof-of-Stake (PoS)
- Start: block 1 PoS bootstrap (requires premine/stake bootstrap rules)
- Owner premine: 2% (disclosed, vesting recommended)
- Remaining supply: 98% distributed by staking/rewards

## Premine (2%)

The 2% premine is intended for development/operations. Recommended controls:

- publish premine address(es)
- use multisig
- publish vesting/unlock schedule

## Next steps

1. Define chain parameters (ports, address prefixes, magic bytes, block time)
2. Define genesis block and premine outputs
3. Implement PoS bootstrap rules for early blocks
4. Implement node networking + sync
5. Implement wallet + staking
6. Testnet before mainnet

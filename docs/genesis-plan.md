# UNIRUST Genesis / Premine Plan (Frozen Draft)

## Frozen decisions

- Fixed supply: **21,000,000 UNIR**
- Premine: **420,000 UNIR (2%)**
- Launch: **PoS from block 1** with bootstrap window
- Bootstrap window: **500 blocks** (special stake-age/history relaxation for premine UTXOs only)
- Block time: **60s**
- Stake min age (normal): **8 hours**
- Coinbase/stake maturity: **60 blocks**

## Premine layout (2%)

| Allocation | % | Amount (UNIR) | Address | Vesting |
|---|---:|---:|---|---|
| Development/ops treasury | 1.0% | 210,000 | TBD_UNIRUST_MULTISIG_1 | 24-month linear monthly |
| Exchange/liquidity reserve | 0.5% | 105,000 | TBD_UNIRUST_MULTISIG_2 | locked then quarterly (12 months) |
| Community/bounties | 0.5% | 105,000 | TBD_UNIRUST_MULTISIG_3 | 24-month linear monthly |

## Genesis generation steps (when node exists)

1. Finalize address prefixes and message magic bytes.
2. Create owner multisig addresses for the 3 premine allocations.
3. Build genesis transaction with the 3 premine outputs (total 420,000 UNIR).
4. Set genesis timestamp/message.
5. Mine/find valid genesis nonce/hash.
6. Hardcode genesis block + params in node/wallet.
7. Start private testnet with 2+ nodes and confirm block 1+ staking from premine.

## Important

A real genesis hash cannot be generated until the UNIRUST block/transaction format and consensus code exist.

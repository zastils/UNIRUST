# UNIRUST Launch Plan (Draft)

## Goal

Start a new PoS chain from block 1 with a 2% owner premine.

## Key design choice

Pure PoS from block 1 requires bootstrap stake. Recommended approach:

- Genesis includes 2% premine outputs to owner-controlled address(es)
- Early-block consensus includes special-case bootstrap so premine can stake
- After bootstrap, normal PoS rules apply

## Parameters to decide

- Total supply / emission schedule
- Block time
- Stake min age
- Maturity
- Reward per block / inflation schedule
- Premine vesting schedule
- Network ports and address prefixes
- Genesis timestamp/message

## Risks

- PoS-from-block-1 bootstrap is consensus-sensitive
- Premine trust risk (mitigate with disclosure + vesting + multisig)
- Wallet/node consensus must match exactly

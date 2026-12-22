# UNIRUST Airdrop Claim Policy (Draft)

## Goal

Reward early **UNIFY** owners with **UNIRUST (UNIR)**.

## Eligibility

- Must be an early UNIFY owner (definition below).
- Must provide **proof of ownership** of a UNIFY address.
- One claim per person/entity (anti-sybil rules apply).

### "Early UNIFY owner" (choose one before launch)

- Option A: UNIFY address held balance before block/time **TBD**
- Option B: first **N** UNIFY addresses by qualifying snapshot
- Option C: proportional snapshot at block **TBD**

**This must be finalized and announced before claims open.**

## Proof of funds (required)

Claimant must sign a message from the UNIFY address using the wallet:

`UNIRUST claim <unirust_address> <date>`

Accepted proof:
- signed message + UNIFY address + UNIRUST receive address

Never accepted:
- private keys
- seed phrases
- screenshots only (not sufficient by themselves)

## Claim process

1. Team publishes snapshot rule + claim window.
2. User submits:
   - UNIFY address
   - signed message proof
   - UNIRUST receive address
3. Team verifies signature and eligibility.
4. Approved claims are published (claim list / CSV).
5. UNIRUST is distributed at launch or vesting schedule.

## Distribution

- Distribution method: **TBD** (genesis allocation / post-launch transfer / claim contract-like process)
- Amount per claimant: **TBD** (fixed or proportional)
- Claim window: **TBD**
- Unclaimed allocation after deadline: **TBD** (treasury / community pool / burned)

## Rules

- No private key sharing.
- Duplicate/fake claims rejected.
- Team may reject suspicious sybil claims.
- Final claim list will be published for transparency.

## Privacy / safety

- Only publish addresses and claim amounts needed for transparency.
- Never ask users for wallet.dat, seed phrase, or private keys.

# UNIRUST Chain Spec (Draft)

This is a draft spec for a new PoS chain. Values marked **DECIDE** need final confirmation before genesis is created.

## 1. Identity

- Chain name: **UNIRUST**
- Ticker: **UNIR**
- Network: new mainnet (no Unify/Bitcoin peers)
- Launch model: **PoS from block 1** with bootstrap rules
- Owner premine: **2% of total supply** (disclosed, vesting recommended)

## 2. Consensus (proposed)

- Consensus: Proof-of-Stake (PoS)
- Block target time: **60 seconds** (DECIDE)
- Difficulty retarget: every block / PoS retarget rule (DECIDE exact algorithm)
- Coinbase/mint maturity: **60 blocks** (DECIDE)
- Minimum stake age: **8 hours** (DECIDE; can be 0 during bootstrap only)
- Max block size: 2 MB (DECIDE)

### PoS-from-block-1 bootstrap (required)

Pure PoS cannot start without existing stake. Bootstrap plan:

1. Genesis block contains premine outputs (2% total supply) to owner address(es).
2. Consensus includes a **bootstrap window** (blocks 1..N, DECIDE N=500 or time-based) with special rules:
   - allow staking from premine UTXOs even with minimal stake history
   - disable/relax stake-age check only inside bootstrap window
   - keep all other signature/kernel checks strict
3. After bootstrap window, normal PoS stake-age and kernel rules apply.

Alternative (simpler, safer): PoW for first N blocks, then PoS.

## 3. Supply / Premine (proposed)

**DECIDE total supply model first.** Two options:

### Option A — Fixed supply (simple)
- Total supply: **21,000,000 UNIR** (DECIDE)
- Premine: **420,000 UNIR (2%)**
- Staking rewards: remaining 20,580,000 UNIR emitted by schedule

### Option B — Initial supply + inflation (PoS-style)
- Initial supply: **10,000,000 UNIR** (DECIDE)
- Premine: **200,000 UNIR (2%)**
- Ongoing staking reward: 1-3%/year or fixed per block (DECIDE)

**Recommended for simplicity:** Option A, fixed 21,000,000 UNIR.

## 4. Premine distribution (2%)

Example for fixed 21,000,000 supply (420,000 UNIR premine):

- 1.0% (210,000 UNIR) — development/ops treasury (multisig, vested)
- 0.5% (105,000 UNIR) — exchange/liquidity reserve (locked/transparent)
- 0.5% (105,000 UNIR) — community/bounties (vested)

All premine addresses must be published before launch.

### Vesting (recommended)

- 0% unlocked at launch except minimal ops liquidity (DECIDE)
- Monthly or quarterly unlock over 24-36 months
- Publish addresses and unlock schedule

## 5. Network parameters (proposed)

| Parameter | Value (draft) |
|---|---|
| P2P port | 28444 (DECIDE) |
| RPC port | 28445 (DECIDE) |
| Address version (pubkey) | 60 (`U` prefix target, DECIDE) |
| Address version (script) | 85 (DECIDE) |
| Secret key version | 188 (DECIDE) |
| Message magic bytes | unique UNIRUST bytes (DECIDE) |
| Bech32 HRP | `unir` (DECIDE, if supported) |

## 6. Genesis (to be generated)

Genesis must be generated after params are frozen.

- Genesis timestamp: TBD
- Genesis message: TBD (e.g. news headline/date)
- Genesis nonce: mined/found
- Genesis hash: generated
- Genesis merkle root: generated
- Genesis output(s): premine UTXOs (2%)

## 7. Reward schedule (draft, Option A)

Example (DECIDE):

- Block reward: **5 UNIR** per block (PoS mint)
- Halving/reduction: every 1,051,200 blocks (~2 years at 60s) or fixed tail emission
- Total emission capped to 20,580,000 UNIR (non-premine)

## 8. Security/launch checklist

- [ ] Freeze params/spec
- [ ] Publish premine addresses + vesting
- [ ] Generate genesis
- [ ] Build node + wallet from same consensus code
- [ ] Private testnet (multi-node)
- [ ] Public testnet
- [ ] Block explorer/faucet/bootstrap
- [ ] Mainnet launch

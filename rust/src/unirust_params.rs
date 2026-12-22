//! UNIRUST chain parameters (new chain).
//! This is separate from the Unify-compatibility test modules in this crate.

pub const NAME: &str = "UNIRUST";
pub const TICKER: &str = "UNIR";
pub const P2P_PORT: u16 = 28444;
pub const RPC_PORT: u16 = 28445;
pub const BLOCK_TIME_SECONDS: u64 = 60;
pub const COINBASE_MATURITY: u32 = 60;
pub const STAKE_MIN_AGE_SECONDS: u64 = 8 * 60 * 60;
pub const BOOTSTRAP_WINDOW_BLOCKS: u32 = 500;
pub const TOTAL_SUPPLY: u64 = 21_000_000;
pub const PREMINE_TOTAL: u64 = 420_000;
pub const COIN: u64 = 100_000_000;

pub const GENESIS_TIME: u32 = 1_766_448_000;
pub const GENESIS_BITS: u32 = 0x1e0ffff0;
pub const GENESIS_NONCE: u32 = 306_628;
pub const GENESIS_HASH_HEX: &str = "b7bf6e20170b6336b9fa347d4b8e267bcda001e05a1833c8a6b27a13751adaad";
pub const GENESIS_MERKLE_HEX: &str = "8c82f5eae83375df08d7bab4f57e1a2960fe3a372b025a104f08c75ad98894c8";
pub const PREMINE_ADDRESS: &str = "VZHv7aNFw98nxvAYNGpqDR5uiRiGWDUc3u";
pub const PREMINE_PUBKEY_HEX: &str = "045b66b2688aa93a297b0f36fb9d38de45d9b9ef0ec2fb779018206557d300e585dd911e39cc33ee0879ba0ec2e3456368f9db78213791cc9c9fb8e91287ec66af";

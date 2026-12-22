#[derive(Debug, Clone, Copy)]
pub struct ChainParams {
    pub name: &'static str,
    pub ticker: &'static str,
    pub p2p_port: u16,
    pub rpc_port: u16,
    pub block_time_seconds: u64,
    pub coinbase_maturity: u32,
    pub stake_min_age_seconds: u64,
    pub bootstrap_window_blocks: u32,
    pub total_supply: u64,
    pub premine_total: u64,
    pub max_money: u64,
}

pub const MAINNET: ChainParams = ChainParams {
    name: "UNIRUST",
    ticker: "UNIR",
    p2p_port: 28444,
    rpc_port: 28445,
    block_time_seconds: 60,
    coinbase_maturity: 60,
    stake_min_age_seconds: 8 * 60 * 60,
    bootstrap_window_blocks: 500,
    total_supply: 21_000_000,
    premine_total: 420_000,
    max_money: 21_000_000,
};

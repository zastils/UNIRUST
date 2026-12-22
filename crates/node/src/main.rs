use unirust_core::{genesis, MAINNET};

fn main() {
    println!("{} node (Rust scaffold)", MAINNET.name);
    println!("ticker={} p2p={} rpc={}", MAINNET.ticker, MAINNET.p2p_port, MAINNET.rpc_port);
    println!("genesis_hash={}", genesis::GENESIS_HASH_HEX);
    println!("premine_address={} amount={} {}", genesis::PREMINE_ADDRESS, genesis::PREMINE_AMOUNT_COIN, MAINNET.ticker);
    println!("status: scaffold only - consensus/p2p/wallet/staking not implemented yet");
}

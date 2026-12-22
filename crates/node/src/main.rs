use unirust_core::params::MAINNET;

fn main() {
    println!("{} node scaffold", MAINNET.name);
    println!("ticker={} p2p={} rpc={}", MAINNET.ticker, MAINNET.p2p_port, MAINNET.rpc_port);
}

use unirust_core::{MAINNET, genesis};

fn main() {
    println!("{} wallet (Rust scaffold)", MAINNET.name);
    println!("network={} genesis={}", MAINNET.name, genesis::GENESIS_HASH_HEX);
    println!("status: scaffold only - key management/wallet DB/staking not implemented yet");
}

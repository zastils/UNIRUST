use crate::block::{Block, BlockHeader};
use crate::tx::{OutPoint, Transaction, TxIn, TxOut};

pub const GENESIS_TIME: u32 = 1_766_448_000; // 2026-12-22 00:00:00 UTC
pub const GENESIS_BITS: u32 = 0x1e0ffff0;
pub const GENESIS_NONCE: u32 = 306_628;
pub const GENESIS_HASH_HEX: &str = "b7bf6e20170b6336b9fa347d4b8e267bcda001e05a1833c8a6b27a13751adaad";
pub const GENESIS_MERKLE_HEX: &str = "8c82f5eae83375df08d7bab4f57e1a2960fe3a372b025a104f08c75ad98894c8";
pub const PREMINE_ADDRESS: &str = "VZHv7aNFw98nxvAYNGpqDR5uiRiGWDUc3u";
pub const PREMINE_AMOUNT_COIN: u64 = 420_000;
pub const COIN: u64 = 100_000_000;

pub fn premine_script_pubkey() -> Vec<u8> {
    // P2PKH script for owner premine address (draft prefix 70)
    // OP_DUP OP_HASH160 PUSH(20) <hash160> OP_EQUALVERIFY OP_CHECKSIG
    let mut s = Vec::with_capacity(25);
    s.push(0x76);
    s.push(0xa9);
    s.push(0x14);
    s.extend_from_slice(&hex::decode("f8434a45fb3bf7447622b1a33f2c03784c15d863").expect("valid hex"));
    s.push(0x88);
    s.push(0xac);
    s
}

pub fn genesis_coinbase() -> Transaction {
    let message = b"UNIRUST 2026-12-22 PoS from block 1";
    let mut script_sig = Vec::new();
    // keep it simple/explicit; exact CScript encoding can be matched during consensus port
    script_sig.extend_from_slice(&(486604799u32).to_le_bytes());
    script_sig.push(message.len() as u8);
    script_sig.extend_from_slice(message);

    Transaction {
        version: 1,
        time: GENESIS_TIME,
        vin: vec![TxIn {
            prevout: OutPoint { txid: [0u8; 32], vout: u32::MAX },
            script_sig,
            sequence: u32::MAX,
        }],
        vout: vec![TxOut {
            value: PREMINE_AMOUNT_COIN * COIN,
            script_pubkey: premine_script_pubkey(),
        }],
        lock_time: 0,
    }
}

pub fn genesis_block() -> Block {
    let tx = genesis_coinbase();
    Block {
        header: BlockHeader {
            version: 1,
            prev_block: [0u8; 32],
            merkle_root: [0u8; 32], // TODO: compute from tx using exact consensus serialization
            time: GENESIS_TIME,
            bits: GENESIS_BITS,
            nonce: GENESIS_NONCE,
        },
        txs: vec![tx],
        block_sig: Vec::new(),
    }
}

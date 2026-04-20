use serde::{Serialize, Deserialize};
use anyhow::Result;
use std::collections::VecDeque;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub from: u32,
    pub to: u32,
    pub amount: u64,
    pub nonce: u32,
    pub signature: Vec<u8>,
}

impl Transaction {
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend(&self.from.to_le_bytes());
        bytes.extend(&self.to.to_le_bytes());
        bytes.extend(&self.amount.to_le_bytes());
        bytes.extend(&self.nonce.to_le_bytes());
        bytes.extend(&self.signature);
        bytes
    }
}

#[derive(Default, Serialize, Deserialize)]
pub struct Mempool {
    transactions: VecDeque<Transaction>,
}

impl Mempool {
    pub fn new() -> Self {
        Self { transactions: VecDeque::new() }
    }

    pub fn add(&mut self, tx: Transaction) -> Result<()> {
        self.transactions.push_back(tx);
        Ok(())
    }

    pub fn get_batch(&self, max_count: usize) -> Vec<Transaction> {
        self.transactions.iter().take(max_count).cloned().collect()
    }

    pub fn remove_batch(&mut self, txs: &[Transaction]) {
        let remove_count = txs.len().min(self.transactions.len());
        self.transactions.drain(0..remove_count);
    }

    pub fn save<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        let data = serde_json::to_string(&self.transactions)?;
        fs::write(path, data)?;
        Ok(())
    }

    pub fn load_or_create<P: AsRef<Path>>(path: P) -> Result<Self> {
        if path.as_ref().exists() {
            let data = fs::read_to_string(path)?;
            let txs: VecDeque<Transaction> = serde_json::from_str(&data)?;
            Ok(Self { transactions: txs })
        } else {
            Ok(Self::new())
        }
    }
}

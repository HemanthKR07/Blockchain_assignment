use anyhow::{Result, anyhow};
use rs_merkle::{MerkleTree, algorithms::Sha256, Hasher};
use serde::{Serialize, Deserialize};
use rand::Rng;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: u32,
    pub balance: u64,
    pub nonce: u32,
}

impl Account {
    pub fn hash(&self) -> [u8; 32] {
        let mut data = Vec::new();
        data.extend(&self.id.to_le_bytes());
        data.extend(&self.balance.to_le_bytes());
        data.extend(&self.nonce.to_le_bytes());
        Sha256::hash(&data)
    }
}

#[derive(Clone)]
pub struct State {
    pub accounts: HashMap<u32, Account>,
    pub tree: MerkleTree<Sha256>,
    current_root: [u8; 32],
}

impl State {
    pub fn new_random(num_accounts: usize) -> Self {
        let mut rng = rand::thread_rng();
        let mut accounts = HashMap::new();
        let mut leaves = Vec::new();
        for i in 0..num_accounts as u32 {
            let acc = Account {
                id: i,
                balance: rng.gen_range(1000..10000),
                nonce: 0,
            };
            accounts.insert(i, acc.clone());
            leaves.push(acc.hash());
        }
        let tree = MerkleTree::<Sha256>::from_leaves(&leaves);
        let current_root = tree.root().unwrap();
        State { accounts, tree, current_root }
    }

    pub fn root(&self) -> [u8; 32] {
        self.current_root
    }

    pub fn update_root(&mut self, new_root: [u8; 32]) {
        self.current_root = new_root;
        // In a full implementation you would rebuild the tree from accounts.
    }

    pub fn apply_transactions(&mut self, txs: &[crate::transaction::Transaction]) -> Result<()> {
        for tx in txs {
            let from = self.accounts.get_mut(&tx.from).ok_or_else(|| anyhow!("Sender not found"))?;
            if from.balance < tx.amount {
                return Err(anyhow!("Insufficient balance"));
            }
            if from.nonce != tx.nonce {
                return Err(anyhow!("Invalid nonce"));
            }
            from.balance -= tx.amount;
            from.nonce += 1;
            let to = self.accounts.get_mut(&tx.to).ok_or_else(|| anyhow!("Recipient not found"))?;
            to.balance += tx.amount;
        }
        Ok(())
    }

    pub fn save_to_disk<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        let data = serde_json::to_string_pretty(&self.accounts)?;
        fs::write(path, data)?;
        Ok(())
    }

    pub fn load_from_disk<P: AsRef<Path>>(path: P) -> Result<Self> {
        let data = fs::read_to_string(path)?;
        let accounts: HashMap<u32, Account> = serde_json::from_str(&data)?;
        let mut leaves = Vec::new();
        for i in 0..accounts.len() as u32 {
            if let Some(acc) = accounts.get(&i) {
                leaves.push(acc.hash());
            } else {
                return Err(anyhow!("Missing account ID {}", i));
            }
        }
        let tree = MerkleTree::<Sha256>::from_leaves(&leaves);
        let current_root = tree.root().unwrap();
        Ok(State { accounts, tree, current_root })
    }
}

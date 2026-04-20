mod cpu;
#[cfg(feature = "cuda")]
mod gpu;

pub use cpu::CpuProver;
pub use cpu::CpuVerifier;   // <-- Add this line to re-export
#[cfg(feature = "cuda")]
pub use gpu::GpuProver;

use anyhow::Result;
use serde::{Serialize, Deserialize};
use crate::state::State;
use crate::transaction::Transaction;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Proof {
    pub claimed_sum: u64,
    pub rounds: Vec<RoundPolynomial>,
    pub final_evaluation: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoundPolynomial {
    pub coeffs: Vec<u64>,
}

pub trait Prover {
    fn prove(&self) -> Result<Proof>;
}

pub fn build_evaluation_table(state: &State, txs: &[Transaction]) -> Vec<u64> {
    let n = txs.len().next_power_of_two();
    let mut evals = vec![0u64; n];
    for (i, tx) in txs.iter().enumerate() {
        let valid = is_valid_transaction(state, tx);
        evals[i] = if valid { 1 } else { 0 };
    }
    evals
}

fn is_valid_transaction(state: &State, tx: &Transaction) -> bool {
    if let Some(from_acc) = state.accounts.get(&tx.from) {
        if from_acc.balance >= tx.amount && from_acc.nonce == tx.nonce {
            return true;
        }
    }
    false
}

pub fn evaluate_mle(evals: &[u64], point: &[u64]) -> u64 {
    let n = evals.len();
    let k = point.len();
    assert_eq!(n, 1 << k);
    let mut current = evals.to_vec();
    for &r in point {
        let half = current.len() / 2;
        for i in 0..half {
            current[i] = current[2 * i] * (1 - r) + current[2 * i + 1] * r;
        }
        current.truncate(half);
    }
    current[0]
}

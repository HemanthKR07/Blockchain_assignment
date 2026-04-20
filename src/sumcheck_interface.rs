// This file is the bridge to your existing Sumcheck implementation.
// Replace the mock functions with calls to your actual prover/verifier.

use anyhow::Result;
use crate::state::State;
use crate::transaction::Transaction;

#[derive(Debug, Clone)]
pub struct SumcheckProof {
    pub data: Vec<u8>, // placeholder for actual proof structure
}

/// Generate a proof that the batch of transactions correctly transitions
/// from `old_root` to `new_root`.
/// `mode` can be "cpu" or "gpu".
pub fn generate_proof(
    old_root: &[u8; 32],
    new_root: &[u8; 32],
    transactions: &[Transaction],
    mode: &str,
) -> Result<SumcheckProof> {
    // TODO: Replace with your actual Sumcheck prover call.
    // Mock: pretend we did work.
    let mut data = Vec::new();
    data.extend(old_root);
    data.extend(new_root);
    for tx in transactions {
        data.extend(&tx.to_bytes());
    }
    data.extend(mode.as_bytes());
    Ok(SumcheckProof { data })
}

/// Verify a Sumcheck proof.
pub fn verify_proof(
    old_root: &[u8; 32],
    new_root: &[u8; 32],
    proof: &SumcheckProof,
) -> Result<bool> {
    // TODO: Replace with your actual Sumcheck verifier call.
    // Mock: check that proof contains both roots and the word "gpu" or "cpu".
    let expected_mode = if proof.data.ends_with(b"cpu") {
        b"cpu"
    } else {
        b"gpu"
    };
    Ok(proof.data.starts_with(old_root) 
        && proof.data[32..64] == *new_root
        && proof.data.ends_with(expected_mode))
}

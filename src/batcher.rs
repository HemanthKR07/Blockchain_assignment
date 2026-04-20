use anyhow::Result;
use crate::state::State;
use crate::transaction::Transaction;
use crate::sumcheck::{Prover, Proof, CpuProver};
#[cfg(feature = "cuda")]
use crate::sumcheck::GpuProver;
use std::time::Instant;
use log::info;

pub struct BatchProver {
    mode: String,
}

impl BatchProver {
    pub fn new(mode: &str) -> Self {
        Self { mode: mode.to_lowercase() }
    }

    pub fn prove_batch(&self, state: &State, txs: &[Transaction]) -> Result<([u8; 32], Proof)> {
        let mut temp_state = state.clone();
        temp_state.apply_transactions(txs)?;
        let new_root = temp_state.root();

        info!("Starting proof generation with mode: {}", self.mode);
        let start = Instant::now();
        
        let proof = if self.mode == "gpu" {
            #[cfg(feature = "cuda")]
            {
                let prover = GpuProver::new(state, txs)?;
                prover.prove()
            }
            #[cfg(not(feature = "cuda"))]
            {
                anyhow::bail!("GPU support not compiled. Enable 'cuda' feature.");
            }
        } else {
            let prover = CpuProver::new(state, txs);
            prover.prove()
        }?;

        let elapsed = start.elapsed();
        info!("Proof generated in {:?}", elapsed);

        Ok((new_root, proof))
    }
}

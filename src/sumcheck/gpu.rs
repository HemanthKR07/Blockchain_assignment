use super::{Prover, Proof, RoundPolynomial, build_evaluation_table};
use anyhow::{Result, anyhow};
use crate::state::State;
use crate::transaction::Transaction;
use cudarc::driver::{CudaDevice, CudaSlice, CudaFunction, LaunchConfig, LaunchAsync, Ptx};
use rand::Rng;
use std::sync::Arc;

// PTX is included at compile time via environment variable set by build.rs
const KERNEL_PTX_DATA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/kernel.ptx"));

pub struct GpuProver {
    evals: Vec<u64>,
    device: Arc<CudaDevice>,
}

impl GpuProver {
    pub fn new(state: &State, txs: &[Transaction]) -> Result<Self> {
        let evals = build_evaluation_table(state, txs);
        let device = CudaDevice::new(0).map_err(|e| anyhow!("CUDA error: {}", e))?;
        Ok(GpuProver { evals, device })
    }

    fn load_kernel(&self) -> Result<CudaFunction> {
        let ptx = Ptx::from_bytes(KERNEL_PTX_DATA.to_vec());
        self.device.load_ptx(ptx, "sumcheck_reduce", &["sumcheck_reduce"])
            .map_err(|e| anyhow!("Failed to load PTX: {}", e))
    }
}

impl Prover for GpuProver {
    fn prove(&self) -> Result<Proof> {
        let n = self.evals.len();
        let num_vars = n.trailing_zeros() as usize;
        let claimed_sum: u64 = self.evals.iter().sum();

        let mut rng = rand::thread_rng();
        let mut rounds = Vec::with_capacity(num_vars);
        let mut challenges = Vec::with_capacity(num_vars);
        let mut current_evals = self.evals.clone();

        let kernel = self.load_kernel()?;

        for var in 0..num_vars {
            let len = 1 << (num_vars - var);
            let half = len / 2;

            // Allocate device memory
            let d_evals: CudaSlice<u64> = self.device.htod_copy(current_evals.clone())
                .map_err(|e| anyhow!("HtoD copy error: {}", e))?;
            let mut d_output = self.device.alloc_zeros::<u64>(2)
                .map_err(|e| anyhow!("Alloc error: {}", e))?;

            // Launch kernel
            let cfg = LaunchConfig::for_num_elems(half as u32);
            unsafe {
                kernel.launch(cfg, (&d_evals, half, &mut d_output))
                    .map_err(|e| anyhow!("Kernel launch error: {}", e))?;
            }
            self.device.synchronize().map_err(|e| anyhow!("Sync error: {}", e))?;

            let mut sums = [0u64; 2];
            self.device.dtoh_copy_into(&d_output, &mut sums)
                .map_err(|e| anyhow!("DtoH copy error: {}", e))?;
            let sum0 = sums[0];
            let sum1 = sums[1];

            let coeffs = vec![sum0, sum1 - sum0];
            rounds.push(RoundPolynomial { coeffs });

            let r_j: u64 = rng.gen_range(0..2);
            challenges.push(r_j);

            // Reduce on CPU (can also be done on GPU)
            let mut next_evals = vec![0u64; half];
            for i in 0..half {
                next_evals[i] = current_evals[2 * i] * (1 - r_j) + current_evals[2 * i + 1] * r_j;
            }
            current_evals = next_evals;
        }

        let final_eval = current_evals[0];
        Ok(Proof {
            claimed_sum,
            rounds,
            final_evaluation: final_eval,
        })
    }
}

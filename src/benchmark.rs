use anyhow::Result;
use crate::state::State;
use crate::transaction::Transaction;
use crate::batcher::BatchProver;
use crate::verifier::verify_batch;
use std::time::Instant;
use colored::*;
use rand::Rng;

pub fn run_benchmark(sizes: &[usize]) -> Result<()> {
    let state = State::new_random(2048);
    let mut rng = rand::thread_rng();
    
    println!("{}", "=== Benchmark: CPU vs GPU Sumcheck ===".bold());
    println!("{:>10} | {:>12} | {:>12} | {:>10}", 
             "Batch Size", "CPU Time (ms)", "GPU Time (ms)", "Speedup");

    for &size in sizes {
        let txs: Vec<Transaction> = (0..size)
            .map(|_| Transaction {
                from: rng.gen_range(0..2048),
                to: rng.gen_range(0..2048),
                amount: rng.gen_range(1..100),
                nonce: 0,
                signature: vec![],
            })
            .collect();

        // CPU run
        let prover_cpu = BatchProver::new("cpu");
        let start = Instant::now();
        let (new_root, proof_cpu) = prover_cpu.prove_batch(&state, &txs)?;
        let cpu_time = start.elapsed().as_millis();
        let valid_cpu = verify_batch(&state.root(), &new_root, &proof_cpu)?;

        // GPU run (fallback to CPU if CUDA not available)
        let prover_gpu = BatchProver::new("gpu");
        let start = Instant::now();
        let (new_root, proof_gpu) = prover_gpu.prove_batch(&state, &txs)?;
        let gpu_time = start.elapsed().as_millis();
        let valid_gpu = verify_batch(&state.root(), &new_root, &proof_gpu)?;

        if !valid_cpu || !valid_gpu {
            eprintln!("Warning: Proof verification failed for batch size {}", size);
        }

        let speedup = cpu_time as f64 / gpu_time as f64;
        println!("{:>10} | {:>12} | {:>12} | {:>10.2}x",
                 size,
                 cpu_time.to_string().cyan(),
                 gpu_time.to_string().green(),
                 speedup);
    }
    Ok(())
}

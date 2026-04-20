use super::{Prover, Proof, RoundPolynomial, build_evaluation_table, evaluate_mle};
use anyhow::Result;
use crate::state::State;
use crate::transaction::Transaction;
use rand::Rng;
use rayon::prelude::*;

pub struct CpuProver {
    evals: Vec<u64>,
}

impl CpuProver {
    pub fn new(state: &State, txs: &[Transaction]) -> Self {
        let evals = build_evaluation_table(state, txs);
        CpuProver { evals }
    }
}

impl Prover for CpuProver {
    fn prove(&self) -> Result<Proof> {
        let n = self.evals.len();
        let num_vars = n.trailing_zeros() as usize;
        let claimed_sum: u64 = self.evals.par_iter().sum();

        let mut rng = rand::thread_rng();
        let mut rounds = Vec::with_capacity(num_vars);
        let mut challenges = Vec::with_capacity(num_vars);
        let mut current_evals = self.evals.clone();

        for var in 0..num_vars {
            let len = 1 << (num_vars - var);
            let half = len / 2;
            
            let sum0: u64 = (0..half).into_par_iter()
                .map(|i| current_evals[2 * i])
                .sum();
            let sum1: u64 = (0..half).into_par_iter()
                .map(|i| current_evals[2 * i + 1])
                .sum();

            let coeffs = vec![sum0, sum1 - sum0];
            rounds.push(RoundPolynomial { coeffs });

            let r_j: u64 = rng.gen_range(0..2);
            challenges.push(r_j);

            let mut next_evals = vec![0u64; half];
            next_evals.par_iter_mut().enumerate().for_each(|(i, val)| {
                *val = current_evals[2 * i] * (1 - r_j) + current_evals[2 * i + 1] * r_j;
            });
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

// Verifier
pub struct CpuVerifier;

impl CpuVerifier {
    pub fn verify(proof: &Proof, evals: &[u64]) -> bool {
        let num_vars = proof.rounds.len();
        let mut rng = rand::thread_rng();
        let mut challenges = Vec::new();
        let mut current_sum = proof.claimed_sum;

        for round in &proof.rounds {
            let p0 = round.coeffs[0];
            let p1 = round.coeffs[0] + round.coeffs[1];
            if p0 + p1 != current_sum {
                return false;
            }
            let r_j: u64 = rng.gen_range(0..2);
            challenges.push(r_j);
            current_sum = p0 * (1 - r_j) + p1 * r_j;
        }

        let expected_final = evaluate_mle(evals, &challenges);
        proof.final_evaluation == expected_final
    }
}

use anyhow::Result;
use clap::{Parser, Subcommand};
use crate::state::State;
use crate::transaction::{Transaction, Mempool};
use crate::batcher::BatchProver;
use crate::benchmark::run_benchmark;
use crate::verifier;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Initialize a new state with given number of accounts
    Init {
        #[arg(long, default_value_t = 1024)]
        accounts: usize,
    },
    /// Start the rollup node (keeps state in memory)
    Node,
    /// Submit a transaction to the mempool
    Transact {
        #[arg(long)]
        from: u32,
        #[arg(long)]
        to: u32,
        #[arg(long)]
        amount: u64,
        #[arg(long, default_value_t = 0)]
        nonce: u32,
    },
    /// Prove a batch of transactions and update state
    Prove {
        #[arg(long, default_value = "cpu")]
        mode: String,
        #[arg(long, default_value_t = 256)]
        batch_size: usize,
    },
    /// Benchmark CPU vs GPU for different batch sizes
    Benchmark {
        #[arg(long, value_delimiter = ',', default_value = "16,64,256,1024")]
        sizes: Vec<usize>,
    },
}

pub fn run(cli: Cli) -> Result<()> {
    match cli.command {
        Commands::Init { accounts } => {
            let state = State::new_random(accounts);
            state.save_to_disk("state.json")?;
            println!("Initialized state with {} accounts.", accounts);
        }
        Commands::Node => {
            let state = Arc::new(Mutex::new(State::load_from_disk("state.json")?));
            let mempool = Arc::new(Mutex::new(Mempool::new()));
            println!("Node running. Press Ctrl+C to stop.");
            loop {
                thread::sleep(Duration::from_secs(1));
                // In a real node you'd have a block production loop here.
            }
        }
        Commands::Transact { from, to, amount, nonce } => {
            let tx = Transaction { from, to, amount, nonce, signature: vec![] };
            let mut mempool = Mempool::load_or_create("mempool.json")?;
            mempool.add(tx)?;
            mempool.save("mempool.json")?;
            println!("Transaction added to mempool.");
        }
        Commands::Prove { mode, batch_size } => {
            let mut state = State::load_from_disk("state.json")?;
            let mut mempool = Mempool::load_or_create("mempool.json")?;
            let txs = mempool.get_batch(batch_size);
            if txs.is_empty() {
                println!("No transactions in mempool.");
                return Ok(());
            }
            let prover = BatchProver::new(&mode);
            let (new_root, proof) = prover.prove_batch(&state, &txs)?;
            let valid = verifier::verify_batch(&state.root(), &new_root, &proof)?;
            if valid {
                state.apply_transactions(&txs)?;
                state.update_root(new_root);
                state.save_to_disk("state.json")?;
                mempool.remove_batch(&txs);
                mempool.save("mempool.json")?;
                println!("Batch proven and state updated.");
            } else {
                println!("Invalid batch proof. State unchanged.");
            }
        }
        Commands::Benchmark { sizes } => {
            run_benchmark(&sizes)?;
        }
    }
    Ok(())
}

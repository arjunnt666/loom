use clap::{Parser, Subcommand};
use loom_core::{Job, Priority};
use loom_queue::{JobQueue, MemoryQueue};
use loom_retry::BackoffPolicy;
use loom_worker::{FlakyHandler, OkHandler, Worker};
use serde_json::json;
use std::sync::Arc;

#[derive(Parser)]
#[command(name = "loom", about = "durable background jobs tooling")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Demo,
    Version,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let cli = Cli::parse();
    match cli.command {
        Commands::Demo => {
            // zero base delay so demo retries are immediately claimable
            let q = Arc::new(MemoryQueue::new().with_backoff(BackoffPolicy {
                base_secs: 0,
                multiplier: 1.0,
                max_secs: 0,
            }));
            q.enqueue(
                Job::new("send_email", json!({"to": "you@example.com"}))
                    .with_priority(Priority::High),
            )
            .await?;
            q.enqueue(
                Job::new("cleanup", json!({"path": "/tmp/x"}))
                    .with_priority(Priority::Low)
                    .with_max_attempts(3),
            )
            .await?;
            q.enqueue(
                Job::new("flaky", json!({}))
                    .with_priority(Priority::Normal)
                    .with_max_attempts(3),
            )
            .await?;

            let worker = Worker::new("demo-worker", Arc::clone(&q));
            let n1 = worker.run_once(&OkHandler, 2).await?;
            let n2 = worker.run_once(&FlakyHandler, 5).await?;
            let n3 = worker.run_once(&FlakyHandler, 5).await?;

            println!(
                "processed ok={} flaky_passes={} pending={}",
                n1,
                n2 + n3,
                q.pending_count().await?
            );
        }
        Commands::Version => println!("loom 0.1.0"),
    }
    Ok(())
}

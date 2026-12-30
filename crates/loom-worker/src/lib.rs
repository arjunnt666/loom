//! Simple poll-loop worker.

use async_trait::async_trait;
use loom_core::{Job, Result};
use loom_queue::JobQueue;
use std::sync::Arc;
use tracing::{error, info};

#[async_trait]
pub trait Handler: Send + Sync {
    async fn handle(&self, job: &Job) -> Result<()>;
}

pub struct Worker<Q: JobQueue> {
    pub id: String,
    pub queue: Arc<Q>,
    pub lease_secs: i64,
}

impl<Q: JobQueue> Worker<Q> {
    pub fn new(id: impl Into<String>, queue: Arc<Q>) -> Self {
        Self {
            id: id.into(),
            queue,
            lease_secs: 30,
        }
    }

    pub async fn run_once<H: Handler>(&self, handler: &H, max: usize) -> Result<usize> {
        let mut n = 0usize;
        for _ in 0..max {
            let Some(job) = self.queue.claim(&self.id, self.lease_secs).await? else {
                break;
            };
            info!(worker = %self.id, job = %job.id, ty = %job.job_type, "claimed");
            match handler.handle(&job).await {
                Ok(()) => {
                    self.queue.ack(job.id).await?;
                    info!(job = %job.id, "acked");
                }
                Err(e) => {
                    error!(job = %job.id, err = %e, "failed");
                    self.queue.fail(job.id, &e.to_string()).await?;
                }
            }
            n += 1;
        }
        Ok(n)
    }
}

pub struct OkHandler;

#[async_trait]
impl Handler for OkHandler {
    async fn handle(&self, _job: &Job) -> Result<()> {
        Ok(())
    }
}

/// Fails the first two attempts, then succeeds. Handy for exercising retries.
pub struct FlakyHandler;

#[async_trait]
impl Handler for FlakyHandler {
    async fn handle(&self, job: &Job) -> Result<()> {
        if job.attempts < 2 {
            return Err(loom_core::LoomError::Worker(format!(
                "attempt {} failed on purpose",
                job.attempts
            )));
        }
        Ok(())
    }
}

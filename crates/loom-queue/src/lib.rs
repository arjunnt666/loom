//! In-memory job queue with claim, ack, fail, and lease reclaim.

use async_trait::async_trait;
use chrono::{Duration, Utc};
use loom_core::{Job, JobId, JobStatus, LoomError, Result};
use loom_retry::BackoffPolicy;
use parking_lot::Mutex;
use std::collections::HashMap;

#[async_trait]
pub trait JobQueue: Send + Sync {
    async fn enqueue(&self, job: Job) -> Result<JobId>;
    async fn claim(&self, worker_id: &str, lease_secs: i64) -> Result<Option<Job>>;
    async fn ack(&self, id: JobId) -> Result<()>;
    async fn fail(&self, id: JobId, error: &str) -> Result<()>;
    async fn get(&self, id: JobId) -> Result<Option<Job>>;
    async fn pending_count(&self) -> Result<usize>;
}

pub struct MemoryQueue {
    jobs: Mutex<HashMap<JobId, Job>>,
    backoff: BackoffPolicy,
}

impl MemoryQueue {
    pub fn new() -> Self {
        Self {
            jobs: Mutex::new(HashMap::new()),
            backoff: BackoffPolicy::default(),
        }
    }

    pub fn with_backoff(mut self, backoff: BackoffPolicy) -> Self {
        self.backoff = backoff;
        self
    }
}

impl Default for MemoryQueue {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl JobQueue for MemoryQueue {
    async fn enqueue(&self, job: Job) -> Result<JobId> {
        let id = job.id;
        self.jobs.lock().insert(id, job);
        Ok(id)
    }

    async fn claim(&self, _worker_id: &str, lease_secs: i64) -> Result<Option<Job>> {
        let now = Utc::now();
        let mut jobs = self.jobs.lock();
        let mut candidates: Vec<(JobId, bool)> = jobs
            .values()
            .filter_map(|j| {
                let pending = j.status == JobStatus::Pending
                    && j.run_at <= now
                    && j.attempts < j.max_attempts;
                let expired = j.status == JobStatus::Running
                    && j.leased_until.map(|t| t <= now).unwrap_or(false);
                if pending {
                    Some((j.id, false))
                } else if expired {
                    Some((j.id, true))
                } else {
                    None
                }
            })
            .collect();
        candidates.sort_by(|a, b| {
            let ja = jobs.get(&a.0).unwrap();
            let jb = jobs.get(&b.0).unwrap();
            jb.priority
                .cmp(&ja.priority)
                .then(ja.run_at.cmp(&jb.run_at))
        });
        let Some((id, reclaim)) = candidates.first().copied() else {
            return Ok(None);
        };
        let job = jobs.get_mut(&id).unwrap();
        job.status = JobStatus::Running;
        if !reclaim {
            job.attempts += 1;
        }
        job.leased_until = Some(now + Duration::seconds(lease_secs));
        Ok(Some(job.clone()))
    }

    async fn ack(&self, id: JobId) -> Result<()> {
        let mut jobs = self.jobs.lock();
        let job = jobs
            .get_mut(&id)
            .ok_or_else(|| LoomError::NotFound(id.to_string()))?;
        job.status = JobStatus::Succeeded;
        job.leased_until = None;
        job.last_error = None;
        Ok(())
    }

    async fn fail(&self, id: JobId, error: &str) -> Result<()> {
        let mut jobs = self.jobs.lock();
        let job = jobs
            .get_mut(&id)
            .ok_or_else(|| LoomError::NotFound(id.to_string()))?;
        job.last_error = Some(error.to_string());
        job.leased_until = None;
        if job.attempts >= job.max_attempts {
            job.status = JobStatus::Dead;
        } else {
            let delay = self.backoff.delay_secs(job.attempts);
            job.status = JobStatus::Pending;
            job.run_at = Utc::now() + Duration::seconds(delay as i64);
        }
        Ok(())
    }

    async fn get(&self, id: JobId) -> Result<Option<Job>> {
        Ok(self.jobs.lock().get(&id).cloned())
    }

    async fn pending_count(&self) -> Result<usize> {
        Ok(self.stats().pending)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct QueueStats {
    pub pending: usize,
    pub running: usize,
    pub succeeded: usize,
    pub dead: usize,
}

impl MemoryQueue {
    pub fn stats(&self) -> QueueStats {
        let mut s = QueueStats::default();
        for j in self.jobs.lock().values() {
            match j.status {
                JobStatus::Pending => s.pending += 1,
                JobStatus::Running => s.running += 1,
                JobStatus::Succeeded => s.succeeded += 1,
                JobStatus::Dead => s.dead += 1,
                JobStatus::Failed => s.pending += 1,
            }
        }
        s
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use loom_core::Priority;
    use serde_json::json;

    #[tokio::test]
    async fn claim_prefers_high_priority() {
        let q = MemoryQueue::new();
        q.enqueue(Job::new("low", json!({})).with_priority(Priority::Low))
            .await
            .unwrap();
        q.enqueue(Job::new("hi", json!({})).with_priority(Priority::High))
            .await
            .unwrap();
        let claimed = q.claim("w1", 30).await.unwrap().unwrap();
        assert_eq!(claimed.job_type, "hi");
    }

    #[tokio::test]
    async fn fail_then_retry() {
        let q = MemoryQueue::new().with_backoff(BackoffPolicy {
            base_secs: 0,
            multiplier: 1.0,
            max_secs: 0,
        });
        let id = q
            .enqueue(Job::new("x", json!({})).with_max_attempts(3))
            .await
            .unwrap();
        let job = q.claim("w", 10).await.unwrap().unwrap();
        assert_eq!(job.id, id);
        q.fail(id, "boom").await.unwrap();
        let after = q.get(id).await.unwrap().unwrap();
        assert_eq!(after.status, JobStatus::Pending);
        assert_eq!(after.attempts, 1);
        let again = q.claim("w", 10).await.unwrap().unwrap();
        assert_eq!(again.id, id);
        assert_eq!(again.attempts, 2);
    }

    #[tokio::test]
    async fn dead_after_max_attempts() {
        let q = MemoryQueue::new().with_backoff(BackoffPolicy {
            base_secs: 0,
            multiplier: 1.0,
            max_secs: 0,
        });
        let id = q
            .enqueue(Job::new("x", json!({})).with_max_attempts(2))
            .await
            .unwrap();
        q.claim("w", 10).await.unwrap();
        q.fail(id, "1").await.unwrap();
        q.claim("w", 10).await.unwrap();
        q.fail(id, "2").await.unwrap();
        let after = q.get(id).await.unwrap().unwrap();
        assert_eq!(after.status, JobStatus::Dead);
    }

    #[tokio::test]
    async fn delay_skips_claim() {
        let q = MemoryQueue::new();
        q.enqueue(Job::new("later", json!({})).with_delay_secs(3600))
            .await
            .unwrap();
        let claimed = q.claim("w", 10).await.unwrap();
        assert!(claimed.is_none());
    }

    #[tokio::test]
    async fn expired_lease_is_reclaimed() {
        let q = MemoryQueue::new();
        let id = q.enqueue(Job::new("mail", json!({}))).await.unwrap();
        let first = q.claim("w1", -1).await.unwrap().unwrap();
        assert_eq!(first.id, id);
        assert_eq!(first.attempts, 1);
        let again = q.claim("w2", 10).await.unwrap().unwrap();
        assert_eq!(again.id, id);
        assert_eq!(again.attempts, 1);
        assert_eq!(again.status, JobStatus::Running);
    }

    #[tokio::test]
    async fn stats_count_dead_after_max_attempts() {
        let q = MemoryQueue::new().with_backoff(BackoffPolicy {
            base_secs: 0,
            multiplier: 1.0,
            max_secs: 0,
        });
        let id = q
            .enqueue(Job::new("x", json!({})).with_max_attempts(1))
            .await
            .unwrap();
        q.claim("w", 10).await.unwrap();
        q.fail(id, "boom").await.unwrap();
        let s = q.stats();
        assert_eq!(s.dead, 1);
        assert_eq!(s.pending, 0);
        assert_eq!(s.running, 0);
    }
}


//! Backoff policies for failed jobs.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackoffPolicy {
    pub base_secs: u64,
    pub multiplier: f64,
    pub max_secs: u64,
}

impl Default for BackoffPolicy {
    fn default() -> Self {
        Self {
            base_secs: 2,
            multiplier: 2.0,
            max_secs: 300,
        }
    }
}

impl BackoffPolicy {
    pub fn delay_secs(&self, attempt: u32) -> u64 {
        if attempt == 0 {
            return self.base_secs;
        }
        let raw = (self.base_secs as f64) * self.multiplier.powi(attempt as i32);
        raw.min(self.max_secs as f64) as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grows_then_caps() {
        let p = BackoffPolicy::default();
        assert_eq!(p.delay_secs(0), 2);
        assert_eq!(p.delay_secs(1), 4);
        assert_eq!(p.delay_secs(2), 8);
        assert!(p.delay_secs(20) <= 300);
    }
}

//! Core types for the loom job scheduler.

pub mod error;
pub mod job;

pub use error::{LoomError, Result};
pub use job::{Job, JobId, JobStatus, Priority};

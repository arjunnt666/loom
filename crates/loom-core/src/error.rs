use thiserror::Error;

pub type Result<T> = std::result::Result<T, LoomError>;

#[derive(Debug, Error)]
pub enum LoomError {
    #[error("not found: {0}")]
    NotFound(String),
    #[error("queue: {0}")]
    Queue(String),
    #[error("worker: {0}")]
    Worker(String),
    #[error("invalid: {0}")]
    Invalid(String),
    #[error("internal: {0}")]
    Internal(String),
}

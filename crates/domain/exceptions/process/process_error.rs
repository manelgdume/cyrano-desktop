use cyrano_shared::errors::{DomainError, ErrorKind};
use thiserror::Error;

/// Errors running shell commands.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ProcessError {
    #[error("{0}")]
    Failed(String),
    #[error("there is no command {0} running in the background")]
    CommandNotFound(u32),
}

pub type ProcessResult<T> = Result<T, ProcessError>;

impl ProcessError {
    pub fn failed(error: impl std::fmt::Display) -> Self {
        Self::Failed(error.to_string())
    }
}

impl From<ProcessError> for DomainError {
    fn from(error: ProcessError) -> Self {
        let kind = match &error {
            ProcessError::Failed(_) => ErrorKind::Unavailable,
            ProcessError::CommandNotFound(_) => ErrorKind::NotFound,
        };
        DomainError::new(kind, error.to_string())
    }
}

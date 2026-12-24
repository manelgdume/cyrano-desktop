use cyrano_shared::errors::{DomainError, ErrorKind};
use thiserror::Error;

/// Errors of integrated terminals.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TerminalError {
    #[error("terminal failed: {0}")]
    Failed(String),
    #[error("terminal not found: {0}")]
    NotFound(String),
}

pub type TerminalResult<T> = Result<T, TerminalError>;

impl TerminalError {
    pub fn failed(error: impl std::fmt::Display) -> Self {
        Self::Failed(error.to_string())
    }
}

impl From<TerminalError> for DomainError {
    fn from(error: TerminalError) -> Self {
        let kind = match &error {
            TerminalError::Failed(_) => ErrorKind::Unavailable,
            TerminalError::NotFound(_) => ErrorKind::NotFound,
        };
        DomainError::new(kind, error.to_string())
    }
}

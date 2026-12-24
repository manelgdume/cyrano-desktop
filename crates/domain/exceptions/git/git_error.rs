use cyrano_shared::errors::{DomainError, ErrorKind};
use thiserror::Error;

/// Errors of git and the code host.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum GitError {
    #[error("git failed: {0}")]
    CommandFailed(String),
    #[error("invalid value for {field}: {reason}")]
    InvalidValue { field: &'static str, reason: String },
}

pub type GitResult<T> = Result<T, GitError>;

impl GitError {
    pub fn command_failed(error: impl std::fmt::Display) -> Self {
        Self::CommandFailed(error.to_string())
    }
}

impl From<GitError> for DomainError {
    fn from(error: GitError) -> Self {
        let kind = match &error {
            GitError::CommandFailed(_) => ErrorKind::Unavailable,
            GitError::InvalidValue { .. } => ErrorKind::InvalidInput,
        };
        DomainError::new(kind, error.to_string())
    }
}

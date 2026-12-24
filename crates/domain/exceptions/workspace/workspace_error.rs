use cyrano_shared::errors::{DomainError, ErrorKind};
use thiserror::Error;

/// Errors of a project's files.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum WorkspaceError {
    #[error("invalid value for {field}: {reason}")]
    InvalidValue { field: &'static str, reason: String },
    #[error("{0}")]
    Io(String),
}

pub type WorkspaceResult<T> = Result<T, WorkspaceError>;

impl WorkspaceError {
    pub fn io(error: impl std::fmt::Display) -> Self {
        Self::Io(error.to_string())
    }
}

impl From<WorkspaceError> for DomainError {
    fn from(error: WorkspaceError) -> Self {
        let kind = match &error {
            WorkspaceError::InvalidValue { .. } => ErrorKind::InvalidInput,
            WorkspaceError::Io(_) => ErrorKind::Unavailable,
        };
        DomainError::new(kind, error.to_string())
    }
}

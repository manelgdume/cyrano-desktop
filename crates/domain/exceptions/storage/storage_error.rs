use cyrano_shared::errors::{DomainError, ErrorKind};
use thiserror::Error;

/// Errors of the repositories.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum StorageError {
    #[error("storage failed: {0}")]
    Unavailable(String),
    /// It clashes with something already stored.
    #[error("already stored: {0}")]
    Conflict(String),
}

pub type StorageResult<T> = Result<T, StorageError>;

impl StorageError {
    pub fn unavailable(error: impl std::fmt::Display) -> Self {
        Self::Unavailable(error.to_string())
    }
}

impl From<StorageError> for DomainError {
    fn from(error: StorageError) -> Self {
        let kind = match &error {
            StorageError::Unavailable(_) => ErrorKind::Unavailable,
            StorageError::Conflict(_) => ErrorKind::Conflict,
        };
        DomainError::new(kind, error.to_string())
    }
}

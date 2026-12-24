use cyrano_shared::errors::{DomainError, ErrorKind};
use thiserror::Error;

/// Errors of permission requests.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PermissionError {
    #[error("permission request not found: {0}")]
    RequestNotFound(String),
}

pub type PermissionResult<T> = Result<T, PermissionError>;

impl From<PermissionError> for DomainError {
    fn from(error: PermissionError) -> Self {
        let kind = match &error {
            PermissionError::RequestNotFound(_) => ErrorKind::NotFound,
        };
        DomainError::new(kind, error.to_string())
    }
}

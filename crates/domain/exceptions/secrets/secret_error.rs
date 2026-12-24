use cyrano_shared::errors::{DomainError, ErrorKind};
use thiserror::Error;

/// Errors of the keychain.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SecretError {
    #[error("secrets failed: {0}")]
    Unavailable(String),
}

pub type SecretResult<T> = Result<T, SecretError>;

impl SecretError {
    pub fn unavailable(error: impl std::fmt::Display) -> Self {
        Self::Unavailable(error.to_string())
    }
}

impl From<SecretError> for DomainError {
    fn from(error: SecretError) -> Self {
        let kind = match &error {
            SecretError::Unavailable(_) => ErrorKind::Unavailable,
        };
        DomainError::new(kind, error.to_string())
    }
}

use super::ErrorKind;
use thiserror::Error;

/// The error every layer returns. Each domain has its own exception enum (in
/// `cyrano_domain::exceptions`) that converts into this one, so `?` carries a domain
/// exception from an adapter up to the UI.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{message}")]
pub struct DomainError {
    pub kind: ErrorKind,
    pub message: String,
}

impl DomainError {
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

pub type DomainResult<T> = Result<T, DomainError>;

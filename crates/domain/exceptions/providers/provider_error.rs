use cyrano_shared::errors::{DomainError, ErrorKind};
use thiserror::Error;

/// Errors of model providers.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ProviderError {
    #[error("provider not found: {0}")]
    NotFound(String),
    #[error("endpoint not found: {0}")]
    EndpointNotFound(String),
    #[error("No API key for {0}. Add one in Settings › API keys.")]
    MissingKey(String),
    #[error("{0}")]
    NoModel(String),
    #[error("invalid value for {field}: {reason}")]
    InvalidValue { field: &'static str, reason: String },
    #[error("llm failed: {0}")]
    RequestFailed(String),
}

pub type ProviderResult<T> = Result<T, ProviderError>;

impl ProviderError {
    pub fn request_failed(error: impl std::fmt::Display) -> Self {
        Self::RequestFailed(error.to_string())
    }
}

impl From<ProviderError> for DomainError {
    fn from(error: ProviderError) -> Self {
        let kind = match &error {
            ProviderError::NotFound(_) => ErrorKind::NotFound,
            ProviderError::EndpointNotFound(_) => ErrorKind::NotFound,
            ProviderError::MissingKey(_) => ErrorKind::Unavailable,
            ProviderError::NoModel(_) => ErrorKind::Unavailable,
            ProviderError::InvalidValue { .. } => ErrorKind::InvalidInput,
            ProviderError::RequestFailed(_) => ErrorKind::Unavailable,
        };
        DomainError::new(kind, error.to_string())
    }
}

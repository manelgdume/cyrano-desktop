use cyrano_shared::errors::{DomainError, ErrorKind};
use thiserror::Error;

/// Errors of the app settings.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SettingsError {
    #[error("invalid value for {field}: {reason}")]
    InvalidValue { field: &'static str, reason: String },
}

pub type SettingsResult<T> = Result<T, SettingsError>;

impl From<SettingsError> for DomainError {
    fn from(error: SettingsError) -> Self {
        let kind = match &error {
            SettingsError::InvalidValue { .. } => ErrorKind::InvalidInput,
        };
        DomainError::new(kind, error.to_string())
    }
}

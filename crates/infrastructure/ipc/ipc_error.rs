use cyrano_shared::errors::{DomainError, ErrorKind};
use serde::Serialize;

/// Error shape sent to the UI: the last step of a domain exception falling through the layers.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct IpcError {
    pub kind: IpcErrorKind,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum IpcErrorKind {
    InvalidInput,
    NotFound,
    Conflict,
    Port,
    Cancelled,
}

impl IpcError {
    pub fn invalid_input(message: impl Into<String>) -> Self {
        Self {
            kind: IpcErrorKind::InvalidInput,
            message: message.into(),
        }
    }
}

impl From<DomainError> for IpcError {
    /// Every failure of a command goes through here, so the ones from outside the app are logged.
    fn from(error: DomainError) -> Self {
        if error.kind == ErrorKind::Unavailable {
            tracing::warn!("a command failed: {error}");
        }
        let kind = match error.kind {
            ErrorKind::InvalidInput => IpcErrorKind::InvalidInput,
            ErrorKind::NotFound => IpcErrorKind::NotFound,
            ErrorKind::Conflict => IpcErrorKind::Conflict,
            ErrorKind::Unavailable => IpcErrorKind::Port,
            ErrorKind::Cancelled => IpcErrorKind::Cancelled,
        };
        Self {
            kind,
            message: error.message,
        }
    }
}

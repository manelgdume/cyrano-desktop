use cyrano_shared::errors::{DomainError, ErrorKind};
use thiserror::Error;

/// Errors of sessions.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SessionError {
    #[error("session not found: {0}")]
    NotFound(String),
    #[error("invalid value for {field}: {reason}")]
    InvalidValue { field: &'static str, reason: String },
    #[error("{0} can't be attached: only images, videos, PDF, Office documents and text files")]
    UnsupportedAttachment(String),
    #[error("{name} is too large to attach: the limit is {limit} MB")]
    AttachmentTooLarge { name: String, limit: u64 },
    #[error("{0} could not be read: the file may be damaged or protected")]
    UnreadableAttachment(String),
}

pub type SessionResult<T> = Result<T, SessionError>;

impl From<SessionError> for DomainError {
    fn from(error: SessionError) -> Self {
        let kind = match &error {
            SessionError::NotFound(_) => ErrorKind::NotFound,
            SessionError::InvalidValue { .. }
            | SessionError::UnsupportedAttachment(_)
            | SessionError::AttachmentTooLarge { .. }
            | SessionError::UnreadableAttachment(_) => ErrorKind::InvalidInput,
        };
        DomainError::new(kind, error.to_string())
    }
}

use cyrano_shared::errors::{DomainError, ErrorKind};
use thiserror::Error;

/// Errors of projects.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ProjectError {
    #[error("project not found: {0}")]
    NotFound(String),
    #[error("invalid value for {field}: {reason}")]
    InvalidValue { field: &'static str, reason: String },
}

pub type ProjectResult<T> = Result<T, ProjectError>;

impl From<ProjectError> for DomainError {
    fn from(error: ProjectError) -> Self {
        let kind = match &error {
            ProjectError::NotFound(_) => ErrorKind::NotFound,
            ProjectError::InvalidValue { .. } => ErrorKind::InvalidInput,
        };
        DomainError::new(kind, error.to_string())
    }
}

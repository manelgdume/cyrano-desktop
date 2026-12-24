use crate::value_objects::SessionStatus;
use cyrano_shared::errors::{DomainError, ErrorKind};
use thiserror::Error;

/// Errors of an agent run.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AgentError {
    #[error("The agent is still working. Stop it first.")]
    Working,
    #[error("run not found: {0}")]
    RunNotFound(String),
    #[error("a run that is {from} can't {action}")]
    InvalidTransition {
        from: SessionStatus,
        action: &'static str,
    },
}

pub type AgentResult<T> = Result<T, AgentError>;

impl From<AgentError> for DomainError {
    fn from(error: AgentError) -> Self {
        let kind = match &error {
            AgentError::Working | AgentError::InvalidTransition { .. } => ErrorKind::Conflict,
            AgentError::RunNotFound(_) => ErrorKind::NotFound,
        };
        DomainError::new(kind, error.to_string())
    }
}

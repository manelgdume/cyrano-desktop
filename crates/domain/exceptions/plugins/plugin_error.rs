use cyrano_shared::errors::{DomainError, ErrorKind};
use thiserror::Error;

/// Errors of plugins and their MCP servers.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PluginError {
    #[error("plugin not found: {0}")]
    NotFound(String),
    #[error("invalid value for {field}: {reason}")]
    InvalidValue { field: &'static str, reason: String },
    #[error("{0}")]
    ServerFailed(String),
    #[error("plugin registry failed: {0}")]
    RegistryUnavailable(String),
    #[error("{0}")]
    SkillsUnavailable(String),
}

pub type PluginResult<T> = Result<T, PluginError>;

impl PluginError {
    pub fn server_failed(error: impl std::fmt::Display) -> Self {
        Self::ServerFailed(error.to_string())
    }

    pub fn skills_unavailable(error: impl std::fmt::Display) -> Self {
        Self::SkillsUnavailable(error.to_string())
    }

    pub fn registry_unavailable(error: impl std::fmt::Display) -> Self {
        Self::RegistryUnavailable(error.to_string())
    }
}

impl From<PluginError> for DomainError {
    fn from(error: PluginError) -> Self {
        let kind = match &error {
            PluginError::NotFound(_) => ErrorKind::NotFound,
            PluginError::InvalidValue { .. } => ErrorKind::InvalidInput,
            PluginError::ServerFailed(_) => ErrorKind::Unavailable,
            PluginError::RegistryUnavailable(_) => ErrorKind::Unavailable,
            PluginError::SkillsUnavailable(_) => ErrorKind::Unavailable,
        };
        DomainError::new(kind, error.to_string())
    }
}

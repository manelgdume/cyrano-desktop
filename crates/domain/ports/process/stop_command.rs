use crate::entities::{CommandOutput, SessionId};
use crate::exceptions::ProcessResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StopCommandInput {
    pub session_id: SessionId,
    pub number: u32,
}

/// Ends a background command and all it started, and gives the last it printed.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait StopCommand: Send + Sync {
    async fn execute(&self, input: StopCommandInput) -> ProcessResult<CommandOutput>;
}

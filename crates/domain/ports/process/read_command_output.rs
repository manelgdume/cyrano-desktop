use crate::entities::{CommandOutput, SessionId};
use crate::exceptions::ProcessResult;
use async_trait::async_trait;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadCommandOutputInput {
    pub session_id: SessionId,
    pub number: u32,
    /// How long to let the command go on before reading, unless it ends first.
    pub wait: Duration,
}

/// What a background command printed since it was last read.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ReadCommandOutput: Send + Sync {
    async fn execute(&self, input: ReadCommandOutputInput) -> ProcessResult<CommandOutput>;
}

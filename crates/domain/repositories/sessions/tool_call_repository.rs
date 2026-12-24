use crate::entities::{AgentRunId, SessionId, ToolCall};
use crate::exceptions::StorageResult;
use async_trait::async_trait;

/// What the agents did with their tools. Each call goes with its run, and a
/// subagent with the call that started it.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ToolCallRepository: Send + Sync {
    async fn save(&self, call: &ToolCall) -> StorageResult<()>;
    /// Oldest first.
    async fn list_by_session(&self, session_id: SessionId) -> StorageResult<Vec<ToolCall>>;
    /// Oldest first.
    async fn list_by_run(&self, run_id: AgentRunId) -> StorageResult<Vec<ToolCall>>;
}

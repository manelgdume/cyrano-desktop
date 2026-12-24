use crate::entities::{AgentRun, AgentRunId, Message, SessionId};
use crate::exceptions::StorageResult;
use async_trait::async_trait;

/// The runs of the agents. Each goes with its prompt: deleting the prompt deletes the run and
/// its tool calls.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait AgentRunRepository: Send + Sync {
    /// Adds a run and the prompt it answers, or neither. Refused while the session has another
    /// one that has not ended.
    async fn create(&self, run: &AgentRun, prompt: &Message) -> StorageResult<()>;
    async fn update(&self, run: &AgentRun) -> StorageResult<()>;
    async fn get(&self, id: AgentRunId) -> StorageResult<Option<AgentRun>>;
    /// The last run of a session.
    async fn get_last(&self, session_id: SessionId) -> StorageResult<Option<AgentRun>>;
    /// Oldest first.
    async fn list_by_session(&self, session_id: SessionId) -> StorageResult<Vec<AgentRun>>;
    /// The last run of each session that is not archived nor a subagent's.
    async fn list_last(&self) -> StorageResult<Vec<AgentRun>>;
    /// Those that have not ended, oldest first.
    async fn list_active(&self) -> StorageResult<Vec<AgentRun>>;
}

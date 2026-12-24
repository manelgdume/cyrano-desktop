use crate::entities::{Session, SessionId};
use crate::exceptions::StorageResult;
use crate::value_objects::SessionChanges;
use async_trait::async_trait;
use time::OffsetDateTime;

/// The conversations with the agents, of every project. Those of subagents are only given by `get`:
/// the lists and the search leave them out.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait SessionRepository: Send + Sync {
    async fn create(&self, session: &Session) -> StorageResult<()>;
    /// Writes only what changes, and gives the session as it is then; `None` when there is no
    /// such session.
    async fn update(
        &self,
        id: SessionId,
        changes: SessionChanges,
        updated_at: OffsetDateTime,
    ) -> StorageResult<Option<Session>>;
    async fn get(&self, id: SessionId) -> StorageResult<Option<Session>>;
    /// Those not archived, oldest first.
    async fn list_active(&self) -> StorageResult<Vec<Session>>;
    /// Oldest first.
    async fn list_archived(&self) -> StorageResult<Vec<Session>>;
    /// At most `limit` active sessions whose messages contain `text`, the last to say it first.
    async fn search(&self, text: &str, limit: usize) -> StorageResult<Vec<Session>>;
    /// Deletes the session with its messages, tool calls, plugin overrides and subagents.
    async fn delete(&self, id: SessionId) -> StorageResult<()>;
}

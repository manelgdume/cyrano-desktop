use crate::entities::{Message, MessageId, SessionId};
use crate::exceptions::StorageResult;
use async_trait::async_trait;

/// Conversation history. Append-only while the agent runs: providers replay it byte for
/// byte. Rewinding cuts it at a message.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait MessageRepository: Send + Sync {
    /// Adds it at the end of its session.
    async fn create(&self, message: &Message) -> StorageResult<()>;
    /// Oldest first.
    async fn list_by_session(&self, session_id: SessionId) -> StorageResult<Vec<Message>>;
    /// Deletes `id` and every later message of the session (rewind).
    async fn delete_from(&self, session_id: SessionId, id: MessageId) -> StorageResult<()>;
}

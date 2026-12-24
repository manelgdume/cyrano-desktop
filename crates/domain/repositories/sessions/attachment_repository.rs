use crate::entities::{AttachmentId, SessionId};
use crate::exceptions::StorageResult;
use async_trait::async_trait;

/// The contents of the files added to prompts, by session. What each one is lives in its
/// message.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait AttachmentRepository: Send + Sync {
    async fn save(&self, session_id: SessionId, id: AttachmentId, data: &[u8]) -> StorageResult<()>;
    async fn get(&self, session_id: SessionId, id: AttachmentId) -> StorageResult<Option<Vec<u8>>>;
    /// Gives another session its own copy (a fork), under the same id.
    async fn copy(&self, id: AttachmentId, from: SessionId, to: SessionId) -> StorageResult<()>;
    async fn delete(&self, session_id: SessionId, id: AttachmentId) -> StorageResult<()>;
    async fn delete_by_session(&self, session_id: SessionId) -> StorageResult<()>;
}

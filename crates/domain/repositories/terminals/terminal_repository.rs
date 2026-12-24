use crate::entities::{ProjectId, Terminal, TerminalId};
use crate::exceptions::StorageResult;
use async_trait::async_trait;

/// The terminal tabs of every project.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait TerminalRepository: Send + Sync {
    async fn create(&self, terminal: &Terminal) -> StorageResult<()>;
    async fn get(&self, id: TerminalId) -> StorageResult<Option<Terminal>>;
    /// Oldest first.
    async fn list(&self) -> StorageResult<Vec<Terminal>>;
    /// Oldest first.
    async fn list_by_project(&self, project_id: ProjectId) -> StorageResult<Vec<Terminal>>;
    async fn delete(&self, id: TerminalId) -> StorageResult<()>;
}

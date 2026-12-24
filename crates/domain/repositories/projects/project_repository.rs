use crate::entities::{Project, ProjectId};
use crate::exceptions::StorageResult;
use async_trait::async_trait;

/// The folders the user works on.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ProjectRepository: Send + Sync {
    async fn save(&self, project: &Project) -> StorageResult<()>;
    async fn get(&self, id: ProjectId) -> StorageResult<Option<Project>>;
    async fn get_by_path(&self, root_path: &str) -> StorageResult<Option<Project>>;
    /// Oldest first.
    async fn list(&self) -> StorageResult<Vec<Project>>;
    /// Deletes the project with everything stored for it (its sessions and their history).
    async fn delete(&self, id: ProjectId) -> StorageResult<()>;
}

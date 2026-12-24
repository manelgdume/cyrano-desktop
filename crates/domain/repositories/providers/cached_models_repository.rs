use crate::entities::CachedModels;
use crate::exceptions::StorageResult;
use async_trait::async_trait;

/// The last fetched model list, while the app runs.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait CachedModelsRepository: Send + Sync {
    async fn save(&self, models: &CachedModels) -> StorageResult<()>;
    async fn get(&self) -> StorageResult<Option<CachedModels>>;
    /// Drops the list, so the next read fetches it again.
    async fn delete(&self) -> StorageResult<()>;
}

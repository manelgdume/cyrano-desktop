use async_trait::async_trait;
use cyrano_domain::entities::CachedModels;
use cyrano_domain::exceptions::StorageResult;
use cyrano_domain::repositories::CachedModelsRepository;
use std::sync::Mutex;

/// The last fetched model list.
#[derive(Default)]
pub struct InMemoryCachedModelsRepository {
    cached: Mutex<Option<CachedModels>>,
}

impl InMemoryCachedModelsRepository {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl CachedModelsRepository for InMemoryCachedModelsRepository {
    async fn save(&self, models: &CachedModels) -> StorageResult<()> {
        *self.cached.lock().unwrap() = Some(models.clone());
        Ok(())
    }

    async fn get(&self) -> StorageResult<Option<CachedModels>> {
        Ok(self.cached.lock().unwrap().clone())
    }

    async fn delete(&self) -> StorageResult<()> {
        *self.cached.lock().unwrap() = None;
        Ok(())
    }
}

#[cfg(test)]
#[path = "in_memory_cached_models_repository_tests.rs"]
mod tests;

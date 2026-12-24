use crate::entities::{ModelInfo, ProviderConfig};
use crate::exceptions::ProviderResult;
use async_trait::async_trait;

/// Models a provider offers right now.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ListLlmModels: Send + Sync {
    async fn execute(&self, config: &ProviderConfig) -> ProviderResult<Vec<ModelInfo>>;
}

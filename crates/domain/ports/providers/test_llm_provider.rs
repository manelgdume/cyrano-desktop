use crate::entities::ProviderConfig;
use crate::exceptions::ProviderResult;
use async_trait::async_trait;

/// Checks a provider's credentials with a cheap call.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait TestLlmProvider: Send + Sync {
    async fn execute(&self, config: &ProviderConfig) -> ProviderResult<()>;
}

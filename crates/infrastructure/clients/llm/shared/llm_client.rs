use async_trait::async_trait;
use cyrano_domain::entities::{LlmRequest, LlmTurn, ModelInfo};
use cyrano_domain::exceptions::ProviderResult;
use cyrano_domain::ports::LlmEventFn;

/// What every provider client can do.
#[async_trait]
pub trait LlmClient: Send + Sync {
    /// Models this provider offers right now.
    async fn list_models(&self) -> ProviderResult<Vec<ModelInfo>>;

    /// Checks the credentials with a cheap call.
    async fn test(&self) -> ProviderResult<()> {
        self.list_models().await.map(|_| ())
    }

    /// Streams one reply. Dropping the future cancels the request.
    async fn stream(&self, request: LlmRequest, on_event: LlmEventFn<'_>) -> ProviderResult<LlmTurn>;
}

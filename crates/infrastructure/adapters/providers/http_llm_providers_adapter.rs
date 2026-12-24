use crate::clients::llm::LlmClientFactory;
use async_trait::async_trait;
use cyrano_domain::entities::{LlmTurn, ModelInfo, ProviderConfig};
use cyrano_domain::exceptions::ProviderResult;
use cyrano_domain::ports::{ListLlmModels, StreamLlmTurn, StreamLlmTurnInput, TestLlmProvider};
use std::sync::Arc;

/// What [`HttpLlmProvidersAdapter`] needs.
pub struct HttpLlmProvidersAdapterDeps {
    pub clients: Arc<LlmClientFactory>,
}

/// Language-model providers, each over its own API.
pub struct HttpLlmProvidersAdapter {
    deps: HttpLlmProvidersAdapterDeps,
}

impl HttpLlmProvidersAdapter {
    pub fn new(deps: HttpLlmProvidersAdapterDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl ListLlmModels for HttpLlmProvidersAdapter {
    async fn execute(&self, config: &ProviderConfig) -> ProviderResult<Vec<ModelInfo>> {
        self.deps.clients.create(config)?.list_models().await
    }
}

#[async_trait]
impl TestLlmProvider for HttpLlmProvidersAdapter {
    async fn execute(&self, config: &ProviderConfig) -> ProviderResult<()> {
        self.deps.clients.create(config)?.test().await
    }
}

#[async_trait]
impl StreamLlmTurn for HttpLlmProvidersAdapter {
    async fn execute<'a>(&self, input: StreamLlmTurnInput<'a>) -> ProviderResult<LlmTurn> {
        let StreamLlmTurnInput {
            config,
            request,
            on_event,
        } = input;
        self.deps.clients.create(config)?.stream(request, on_event).await
    }
}

#[cfg(test)]
#[path = "http_llm_providers_adapter_tests.rs"]
mod tests;

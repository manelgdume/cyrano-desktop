use crate::request::ClearProviderKeyServiceRequest;
use cyrano_domain::entities::ProviderSpec;
use cyrano_domain::repositories::{CachedModelsRepository, SecretRepository};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ClearProviderKeyService`] needs.
pub struct ClearProviderKeyServiceDeps {
    pub secrets: Arc<dyn SecretRepository>,
    pub cached: Arc<dyn CachedModelsRepository>,
}

/// Removes a provider's API key from the OS keychain and drops the cached model list.
pub struct ClearProviderKeyService {
    deps: ClearProviderKeyServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl ClearProviderKeyService {
    pub fn new(deps: ClearProviderKeyServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(&self, request: ClearProviderKeyServiceRequest<'a>) -> Result<(), DomainError> {
        let ClearProviderKeyServiceRequest { provider_id } = request;
        self.deps
            .secrets
            .delete(&ProviderSpec::secret_key(provider_id))
            .await?;
        self.deps.cached.delete().await.map_err(DomainError::from)
    }
}

#[cfg(test)]
#[path = "clear_provider_key_service_tests.rs"]
mod tests;

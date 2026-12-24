use crate::request::StoreProviderKeyServiceRequest;
use cyrano_domain::entities::ProviderSpec;
use cyrano_domain::exceptions::ProviderError;
use cyrano_domain::repositories::{CachedModelsRepository, SecretRepository};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`StoreProviderKeyService`] needs.
pub struct StoreProviderKeyServiceDeps {
    pub secrets: Arc<dyn SecretRepository>,
    pub cached: Arc<dyn CachedModelsRepository>,
}

/// Saves a provider's API key in the OS keychain and drops the cached model list.
pub struct StoreProviderKeyService {
    deps: StoreProviderKeyServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl StoreProviderKeyService {
    pub fn new(deps: StoreProviderKeyServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(&self, input: StoreProviderKeyServiceRequest<'a>) -> Result<(), DomainError> {
        let key = input.key.trim();
        if key.is_empty() {
            return Err(ProviderError::InvalidValue {
                field: "api_key",
                reason: "must not be empty".into(),
            }
            .into());
        }
        let secret = ProviderSpec::secret_key(input.provider_id);
        self.deps.secrets.save(&secret, key).await?;
        self.deps.cached.delete().await.map_err(DomainError::from)
    }
}

#[cfg(test)]
#[path = "store_provider_key_service_tests.rs"]
mod tests;

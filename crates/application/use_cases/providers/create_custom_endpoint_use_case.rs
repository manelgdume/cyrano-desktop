use crate::request::{
    ClearProviderKeyServiceRequest, CreateCustomEndpointUseCaseRequest, StoreProviderKeyServiceRequest,
};
use crate::response::CreateCustomEndpointUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{ClearProviderKeyService, StoreProviderKeyService};
use cyrano_domain::entities::{CustomEndpoint, CustomEndpointId, Settings};
use cyrano_domain::exceptions::ProviderError;
use cyrano_domain::ports::GenerateId;
use cyrano_domain::repositories::CachedModelsRepository;
use cyrano_domain::repositories::SettingsRepository;
use cyrano_shared::errors::{DomainError, OrLog};
use std::sync::Arc;

/// What [`CreateCustomEndpointUseCase`] needs.
pub struct CreateCustomEndpointUseCaseDeps {
    pub settings: Arc<dyn SettingsRepository>,
    pub store_key: Arc<StoreProviderKeyService>,
    /// Undoes the key of an endpoint that could not be saved.
    pub delete_key: Arc<ClearProviderKeyService>,
    pub cached: Arc<dyn CachedModelsRepository>,
    pub ids: Arc<dyn GenerateId>,
}

/// "Add endpoint": an OpenAI-compatible server with an optional key.
pub struct CreateCustomEndpointUseCase {
    deps: CreateCustomEndpointUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl CreateCustomEndpointUseCase {
    pub fn new(deps: CreateCustomEndpointUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        input: CreateCustomEndpointUseCaseRequest,
    ) -> Result<CreateCustomEndpointUseCaseResponse, DomainError> {
        let name = input.name.trim();
        if name.is_empty() {
            return Err(ProviderError::InvalidValue {
                field: "endpoint.name",
                reason: "must not be empty".into(),
            }
            .into());
        }
        let mut settings = self.deps.settings.get().await?;
        let endpoint = CustomEndpoint {
            id: CustomEndpointId(self.deps.ids.execute()),
            name: name.to_string(),
            base_url: input.base_url.trim().trim_end_matches('/').to_string(),
        };
        settings.custom_endpoints.push(endpoint.clone());
        let settings = settings.validated()?;
        let key = input.api_key.as_deref().filter(|key| !key.trim().is_empty());
        match key {
            Some(key) => self.save_with_key(&settings, &endpoint, key).await?,
            None => self.deps.settings.save(&settings).await?,
        }
        self.deps.cached.delete().await?;
        Ok(CreateCustomEndpointUseCaseResponse { settings })
    }
}

impl CreateCustomEndpointUseCase {
    /// The key goes first: an endpoint is never left without the key it was added with. If
    /// either fails, nothing of it stays and it can be added again.
    async fn save_with_key(
        &self,
        settings: &Settings,
        endpoint: &CustomEndpoint,
        key: &str,
    ) -> Result<(), DomainError> {
        let provider_id = &endpoint.provider_id();
        let stored = self
            .deps
            .store_key
            .execute(StoreProviderKeyServiceRequest { provider_id, key })
            .await;
        let saved = match stored {
            Ok(()) => self.deps.settings.save(settings).await.map_err(DomainError::from),
            Err(error) => Err(error),
        };
        if saved.is_err() {
            self.deps
                .delete_key
                .execute(ClearProviderKeyServiceRequest { provider_id })
                .await
                .or_log("delete the key of an endpoint that was not saved");
        }
        saved
    }
}

#[cfg(test)]
#[path = "create_custom_endpoint_use_case_tests.rs"]
mod tests;

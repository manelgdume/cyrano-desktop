use crate::request::{ClearProviderKeyServiceRequest, DeleteCustomEndpointUseCaseRequest};
use crate::response::DeleteCustomEndpointUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ClearProviderKeyService;
use cyrano_domain::entities::CustomEndpoint;
use cyrano_domain::exceptions::ProviderError;
use cyrano_domain::repositories::CachedModelsRepository;
use cyrano_domain::repositories::SettingsRepository;
use cyrano_shared::errors::{DomainError, OrLog};
use std::sync::Arc;

/// What [`DeleteCustomEndpointUseCase`] needs.
pub struct DeleteCustomEndpointUseCaseDeps {
    pub settings: Arc<dyn SettingsRepository>,
    pub delete_key: Arc<ClearProviderKeyService>,
    pub cached: Arc<dyn CachedModelsRepository>,
}

pub struct DeleteCustomEndpointUseCase {
    deps: DeleteCustomEndpointUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl DeleteCustomEndpointUseCase {
    pub fn new(deps: DeleteCustomEndpointUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: DeleteCustomEndpointUseCaseRequest,
    ) -> Result<DeleteCustomEndpointUseCaseResponse, DomainError> {
        let DeleteCustomEndpointUseCaseRequest { id } = request;
        let mut settings = self.deps.settings.get().await?;
        let before = settings.custom_endpoints.len();
        settings.custom_endpoints.retain(|endpoint| endpoint.id != id);
        if settings.custom_endpoints.len() == before {
            return Err(DomainError::from(ProviderError::EndpointNotFound(id.to_string())));
        }
        self.deps.settings.save(&settings).await?;
        self.deps
            .delete_key
            .execute(ClearProviderKeyServiceRequest {
                provider_id: &CustomEndpoint::provider_id_of(id),
            })
            .await
            .or_log("delete the key of a deleted endpoint");
        self.deps.cached.delete().await?;
        Ok(DeleteCustomEndpointUseCaseResponse { settings })
    }
}

#[cfg(test)]
#[path = "delete_custom_endpoint_use_case_tests.rs"]
mod tests;

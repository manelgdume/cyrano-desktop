use crate::request::{ListProviderSpecsServiceRequest, ReadProviderKeyServiceRequest};
use crate::response::ListProvidersUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{ListProviderSpecsService, ReadProviderKeyService};
use cyrano_domain::entities::ProviderSpec;
use cyrano_domain::repositories::SettingsRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// A provider as Settings › API keys shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct ProviderStatus {
    pub spec: ProviderSpec,
    pub has_key: bool,
}

/// What [`ListProvidersUseCase`] needs.
pub struct ListProvidersUseCaseDeps {
    pub settings: Arc<dyn SettingsRepository>,
    pub specs: Arc<ListProviderSpecsService>,
    pub keys: Arc<ReadProviderKeyService>,
}

/// Every provider and whether it has a key.
pub struct ListProvidersUseCase {
    deps: ListProvidersUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ListProvidersUseCase {
    pub fn new(deps: ListProvidersUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self) -> Result<ListProvidersUseCaseResponse, DomainError> {
        let settings = self.deps.settings.get().await?;
        let mut providers = Vec::new();
        for spec in self
            .deps
            .specs
            .execute(ListProviderSpecsServiceRequest { settings: &settings })
            .specs
        {
            let has_key = self
                .deps
                .keys
                .execute(ReadProviderKeyServiceRequest {
                    provider_id: &spec.id,
                })
                .await?
                .key
                .is_some();
            providers.push(ProviderStatus { spec, has_key });
        }
        Ok(ListProvidersUseCaseResponse { providers })
    }
}

#[cfg(test)]
#[path = "list_providers_use_case_tests.rs"]
mod tests;

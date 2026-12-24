use crate::request::{
    BuildProviderConfigServiceRequest, ListProviderSpecsServiceRequest, ResolveProviderConfigServiceRequest,
};
use crate::response::ResolveProviderConfigServiceResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{BuildProviderConfigService, ListProviderSpecsService};
use cyrano_domain::exceptions::ProviderError;
use cyrano_domain::repositories::SettingsRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ResolveProviderConfigService`] needs.
pub struct ResolveProviderConfigServiceDeps {
    pub settings: Arc<dyn SettingsRepository>,
    pub specs: Arc<ListProviderSpecsService>,
    pub build: Arc<BuildProviderConfigService>,
}

/// How to reach a provider, looked up by id, with its key.
pub struct ResolveProviderConfigService {
    deps: ResolveProviderConfigServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl ResolveProviderConfigService {
    pub fn new(deps: ResolveProviderConfigServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(
        &self,
        request: ResolveProviderConfigServiceRequest<'a>,
    ) -> Result<ResolveProviderConfigServiceResponse, DomainError> {
        let ResolveProviderConfigServiceRequest { provider_id } = request;
        let settings = self.deps.settings.get().await?;
        let spec = self
            .deps
            .specs
            .execute(ListProviderSpecsServiceRequest { settings: &settings })
            .specs
            .into_iter()
            .find(|spec| spec.id == provider_id)
            .ok_or_else(|| DomainError::from(ProviderError::NotFound(provider_id.to_string())))?;
        let config = self
            .deps
            .build
            .execute(BuildProviderConfigServiceRequest { spec: &spec })
            .await?
            .config;
        Ok(ResolveProviderConfigServiceResponse { config })
    }
}

#[cfg(test)]
#[path = "resolve_provider_config_service_tests.rs"]
mod tests;

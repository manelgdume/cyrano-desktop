use crate::request::GetPluginServiceRequest;
use crate::response::GetPluginServiceResponse;
use cyrano_domain::exceptions::PluginError;
use cyrano_domain::repositories::PluginRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`GetPluginService`] needs.
pub struct GetPluginServiceDeps {
    pub plugins: Arc<dyn PluginRepository>,
}

/// An installed plugin, or `NotFound`.
pub struct GetPluginService {
    deps: GetPluginServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl GetPluginService {
    pub fn new(deps: GetPluginServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: GetPluginServiceRequest,
    ) -> Result<GetPluginServiceResponse, DomainError> {
        let GetPluginServiceRequest { id } = request;
        self.deps
            .plugins
            .list()
            .await?
            .into_iter()
            .find(|plugin| plugin.id == id)
            .ok_or_else(|| DomainError::from(PluginError::NotFound(id.to_string())))
            .map(|plugin| GetPluginServiceResponse { plugin })
    }
}

#[cfg(test)]
#[path = "get_plugin_service_tests.rs"]
mod tests;

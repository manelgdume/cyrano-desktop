use crate::response::ListActivePluginsServiceResponse;
use cyrano_domain::repositories::PluginRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ListActivePluginsService`] needs.
pub struct ListActivePluginsServiceDeps {
    pub plugins: Arc<dyn PluginRepository>,
}

/// The plugins that are on: the ones agents use.
pub struct ListActivePluginsService {
    deps: ListActivePluginsServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl ListActivePluginsService {
    pub fn new(deps: ListActivePluginsServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self) -> Result<ListActivePluginsServiceResponse, DomainError> {
        let mut plugins = self.deps.plugins.list().await?;
        plugins.retain(|plugin| plugin.enabled);
        Ok(ListActivePluginsServiceResponse { plugins })
    }
}

#[cfg(test)]
#[path = "list_active_plugins_service_tests.rs"]
mod tests;

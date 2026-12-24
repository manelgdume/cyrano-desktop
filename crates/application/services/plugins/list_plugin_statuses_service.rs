use crate::response::ListPluginStatusesServiceResponse;
use cyrano_domain::entities::{Plugin, PluginId, ServerState};
use cyrano_domain::repositories::{PluginRepository, PluginServerRepository};
use cyrano_shared::errors::DomainError;
use std::collections::HashMap;
use std::sync::Arc;

/// One plugin as the Plugins page shows it.
#[derive(Debug, Clone, PartialEq)]
pub struct PluginStatus {
    pub plugin: Plugin,
    pub server: Option<ServerState>,
}

/// What [`ListPluginStatusesService`] needs.
pub struct ListPluginStatusesServiceDeps {
    pub plugins: Arc<dyn PluginRepository>,
    pub servers: Arc<dyn PluginServerRepository>,
}

/// Every plugin and its server.
pub struct ListPluginStatusesService {
    deps: ListPluginStatusesServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl ListPluginStatusesService {
    pub fn new(deps: ListPluginStatusesServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self) -> Result<ListPluginStatusesServiceResponse, DomainError> {
        let plugins = self.deps.plugins.list().await?;
        let servers = self.deps.servers.list().await?;
        let mut servers: HashMap<PluginId, ServerState> = servers
            .into_iter()
            .map(|server| (server.plugin_id, server.state))
            .collect();
        let statuses = plugins
            .into_iter()
            .map(|plugin| PluginStatus {
                server: servers.remove(&plugin.id),
                plugin,
            })
            .collect();
        Ok(ListPluginStatusesServiceResponse { statuses })
    }
}

#[cfg(test)]
#[path = "list_plugin_statuses_service_tests.rs"]
mod tests;

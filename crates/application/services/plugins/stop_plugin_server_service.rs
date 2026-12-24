use crate::request::StopPluginServerServiceRequest;
use cyrano_domain::ports::{DisconnectMcpServer, EmitEvent};
use cyrano_domain::repositories::{McpToolRouteRepository, PluginServerRepository};
use cyrano_domain::value_objects::DomainEvent;
use cyrano_shared::errors::OrLog;
use std::sync::Arc;

/// What [`StopPluginServerService`] needs.
pub struct StopPluginServerServiceDeps {
    pub disconnect: Arc<dyn DisconnectMcpServer>,
    pub events: Arc<dyn EmitEvent>,
    pub servers: Arc<dyn PluginServerRepository>,
    pub routes: Arc<dyn McpToolRouteRepository>,
}

/// Disconnects a plugin's MCP server and forgets its tools.
pub struct StopPluginServerService {
    deps: StopPluginServerServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl StopPluginServerService {
    pub fn new(deps: StopPluginServerServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self, request: StopPluginServerServiceRequest) {
        let StopPluginServerServiceRequest { id } = request;
        if self.deps.servers.delete(id).await.unwrap_or(false) {
            self.deps.disconnect.execute(id).await;
            self.deps.events.execute(DomainEvent::PluginsUpdated);
        }
        self.deps
            .routes
            .delete_by_plugin(id)
            .await
            .or_log("delete the tool routes of a plugin");
    }
}

#[cfg(test)]
#[path = "stop_plugin_server_service_tests.rs"]
mod tests;

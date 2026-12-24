use crate::request::{
    ConnectPluginServerServiceRequest, RestartPluginServerServiceRequest, StopPluginServerServiceRequest,
};
use crate::response::RestartPluginServerServiceResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{ConnectPluginServerService, StopPluginServerService};
use std::sync::Arc;

/// What [`RestartPluginServerService`] needs.
pub struct RestartPluginServerServiceDeps {
    pub stop: Arc<StopPluginServerService>,
    pub connect: Arc<ConnectPluginServerService>,
}

/// Reconnects a plugin's MCP server (after "Retry" or a config change).
pub struct RestartPluginServerService {
    deps: RestartPluginServerServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl RestartPluginServerService {
    pub fn new(deps: RestartPluginServerServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(
        &self,
        request: RestartPluginServerServiceRequest<'a>,
    ) -> RestartPluginServerServiceResponse {
        let RestartPluginServerServiceRequest { plugin } = request;
        self.deps
            .stop
            .execute(StopPluginServerServiceRequest { id: plugin.id })
            .await;
        let state = self
            .deps
            .connect
            .execute(ConnectPluginServerServiceRequest { plugin })
            .await
            .state;
        RestartPluginServerServiceResponse { state }
    }
}

#[cfg(test)]
#[path = "restart_plugin_server_service_tests.rs"]
mod tests;

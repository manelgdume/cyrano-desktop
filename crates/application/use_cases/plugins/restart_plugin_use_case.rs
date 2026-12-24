use crate::request::{
    GetPluginServiceRequest, RestartPluginServerServiceRequest, RestartPluginUseCaseRequest,
};
#[cfg_attr(test, mockall_double::double)]
use crate::services::{GetPluginService, RestartPluginServerService};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`RestartPluginUseCase`] needs.
pub struct RestartPluginUseCaseDeps {
    pub get_plugin: Arc<GetPluginService>,
    pub restart: Arc<RestartPluginServerService>,
}

/// "Retry" on a plugin whose MCP server failed.
pub struct RestartPluginUseCase {
    deps: RestartPluginUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl RestartPluginUseCase {
    pub fn new(deps: RestartPluginUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self, request: RestartPluginUseCaseRequest) -> Result<(), DomainError> {
        let RestartPluginUseCaseRequest { id } = request;
        let plugin = self
            .deps
            .get_plugin
            .execute(GetPluginServiceRequest { id })
            .await?;
        self.deps
            .restart
            .execute(RestartPluginServerServiceRequest {
                plugin: &plugin.plugin,
            })
            .await;
        Ok(())
    }
}

#[cfg(test)]
#[path = "restart_plugin_use_case_tests.rs"]
mod tests;

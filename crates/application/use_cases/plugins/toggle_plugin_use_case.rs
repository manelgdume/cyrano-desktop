use crate::request::{GetPluginServiceRequest, StopPluginServerServiceRequest, TogglePluginUseCaseRequest};
#[cfg_attr(test, mockall_double::double)]
use crate::services::{GetPluginService, StopPluginServerService};
use cyrano_domain::ports::EmitEvent;
use cyrano_domain::repositories::PluginRepository;
use cyrano_domain::value_objects::DomainEvent;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`TogglePluginUseCase`] needs.
pub struct TogglePluginUseCaseDeps {
    pub get_plugin: Arc<GetPluginService>,
    pub plugins: Arc<dyn PluginRepository>,
    pub stop: Arc<StopPluginServerService>,
    pub events: Arc<dyn EmitEvent>,
}

/// Turns a plugin on or off, for every session.
pub struct TogglePluginUseCase {
    deps: TogglePluginUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl TogglePluginUseCase {
    pub fn new(deps: TogglePluginUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self, request: TogglePluginUseCaseRequest) -> Result<(), DomainError> {
        let TogglePluginUseCaseRequest { id, enabled } = request;
        let mut plugin = self
            .deps
            .get_plugin
            .execute(GetPluginServiceRequest { id })
            .await?
            .plugin;
        plugin.enabled = enabled;
        self.deps.plugins.save(&plugin).await?;
        if !enabled {
            self.deps
                .stop
                .execute(StopPluginServerServiceRequest { id })
                .await;
        }
        self.deps.events.execute(DomainEvent::PluginsUpdated);
        Ok(())
    }
}

#[cfg(test)]
#[path = "toggle_plugin_use_case_tests.rs"]
mod tests;

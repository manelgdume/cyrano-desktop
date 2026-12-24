use crate::request::{
    GetPluginServiceRequest, StopPluginServerServiceRequest, UninstallPluginUseCaseRequest,
};
#[cfg_attr(test, mockall_double::double)]
use crate::services::{GetPluginService, StopPluginServerService};
use cyrano_domain::ports::{DeleteSkillFiles, EmitEvent};
use cyrano_domain::repositories::{PluginRepository, SecretRepository};
use cyrano_domain::value_objects::{DomainEvent, PluginKind};
use cyrano_shared::errors::{DomainError, OrLog};
use std::sync::Arc;

/// What [`UninstallPluginUseCase`] needs.
pub struct UninstallPluginUseCaseDeps {
    pub get_plugin: Arc<GetPluginService>,
    pub plugins: Arc<dyn PluginRepository>,
    pub stop: Arc<StopPluginServerService>,
    /// Where the server's tokens and keys are.
    pub secrets: Arc<dyn SecretRepository>,
    pub delete_files: Arc<dyn DeleteSkillFiles>,
    pub events: Arc<dyn EmitEvent>,
}

pub struct UninstallPluginUseCase {
    deps: UninstallPluginUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl UninstallPluginUseCase {
    pub fn new(deps: UninstallPluginUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self, request: UninstallPluginUseCaseRequest) -> Result<(), DomainError> {
        let UninstallPluginUseCaseRequest { id } = request;
        let plugin = self
            .deps
            .get_plugin
            .execute(GetPluginServiceRequest { id })
            .await?
            .plugin;
        self.deps
            .stop
            .execute(StopPluginServerServiceRequest { id })
            .await;
        self.deps.plugins.delete(id).await?;
        for name in plugin.secret_names() {
            self.deps
                .secrets
                .delete(&plugin.secret_key(name))
                .await
                .or_log("delete a secret of an uninstalled plugin");
        }
        if plugin.kind() == PluginKind::Skill {
            let deleted = self.deps.delete_files.execute(id).await;
            deleted.or_log("delete the files of an uninstalled skill");
        }
        self.deps.events.execute(DomainEvent::PluginsUpdated);
        Ok(())
    }
}

#[cfg(test)]
#[path = "uninstall_plugin_use_case_tests.rs"]
mod tests;

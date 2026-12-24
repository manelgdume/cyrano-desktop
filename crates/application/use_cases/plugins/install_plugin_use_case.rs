use crate::request::{
    CheckSkillNameServiceRequest, InstallPluginUseCaseRequest, RestartPluginServerServiceRequest,
};
use crate::response::InstallPluginUseCaseResponse;
use crate::services::PluginStatus;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{CheckSkillNameService, RestartPluginServerService};
use cyrano_domain::entities::{Plugin, PluginId, ServerState};
use cyrano_domain::exceptions::PluginError;
use cyrano_domain::ports::{CurrentTime, EmitEvent, GenerateId};
use cyrano_domain::repositories::{PluginRepository, SecretRepository};
use cyrano_domain::value_objects::{DomainEvent, PluginKind};
use cyrano_shared::errors::{DomainError, OrLog};
use std::sync::Arc;

/// What [`InstallPluginUseCase`] needs.
pub struct InstallPluginUseCaseDeps {
    pub check_skill_name: Arc<CheckSkillNameService>,
    pub plugins: Arc<dyn PluginRepository>,
    pub restart: Arc<RestartPluginServerService>,
    /// Where the server's tokens and keys go.
    pub secrets: Arc<dyn SecretRepository>,
    pub events: Arc<dyn EmitEvent>,
    pub ids: Arc<dyn GenerateId>,
    pub clock: Arc<dyn CurrentTime>,
}

/// Installs a plugin and, for an MCP server, connects it.
pub struct InstallPluginUseCase {
    deps: InstallPluginUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl InstallPluginUseCase {
    pub fn new(deps: InstallPluginUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        input: InstallPluginUseCaseRequest,
    ) -> Result<InstallPluginUseCaseResponse, DomainError> {
        let plugin = Plugin::new(
            PluginId(self.deps.ids.execute()),
            &input.name,
            &input.description,
            input.spec,
            input.source,
            self.deps.clock.execute(),
        )?;
        if plugin.kind() == PluginKind::Skill {
            let request = CheckSkillNameServiceRequest {
                name: &plugin.name,
                id: plugin.id,
            };
            self.deps.check_skill_name.execute(request).await?;
        }
        let secrets = Self::check_secrets(&plugin, &input.secrets)?;
        if let Err(error) = self.save_with_secrets(&plugin, &secrets).await {
            self.delete_secrets(&secrets).await;
            return Err(error);
        }
        let server = self.start_server(&plugin).await;
        self.deps.events.execute(DomainEvent::PluginsUpdated);
        Ok(InstallPluginUseCaseResponse {
            plugin: PluginStatus { plugin, server },
        })
    }
}

impl InstallPluginUseCase {
    /// The server's tokens and keys: where each goes in the keychain, and its value. Every
    /// secret the transport names needs one, and only those.
    fn check_secrets<'a>(
        plugin: &Plugin,
        values: &'a [(String, String)],
    ) -> Result<Vec<(String, &'a str)>, DomainError> {
        if let Some((extra, _)) = values
            .iter()
            .find(|(given, _)| !plugin.secret_names().contains(given))
        {
            return Err(PluginError::InvalidValue {
                field: "plugin.secrets",
                reason: format!("{extra} is not a secret of this server"),
            }
            .into());
        }
        plugin
            .secret_names()
            .iter()
            .map(|name| {
                let value = values
                    .iter()
                    .find(|(given, _)| given == name)
                    .map(|(_, value)| value.trim())
                    .filter(|value| !value.is_empty())
                    .ok_or_else(|| PluginError::InvalidValue {
                        field: "plugin.secrets",
                        reason: format!("{name} needs a value"),
                    })?;
                Ok((plugin.secret_key(name), value))
            })
            .collect()
    }

    async fn save_with_secrets(
        &self,
        plugin: &Plugin,
        secrets: &[(String, &str)],
    ) -> Result<(), DomainError> {
        for (key, value) in secrets {
            self.deps.secrets.save(key, value).await?;
        }
        self.deps.plugins.save(plugin).await.map_err(DomainError::from)
    }

    /// Leaves none in the keychain, where the user would not find them. What is reported is
    /// why the plugin was not installed, so a failure here is not.
    async fn delete_secrets(&self, secrets: &[(String, &str)]) {
        for (key, _) in secrets {
            self.deps
                .secrets
                .delete(key)
                .await
                .or_log("delete a secret of a plugin that was not installed");
        }
    }

    /// An MCP server is connected right away so the user sees whether it works.
    async fn start_server(&self, plugin: &Plugin) -> Option<ServerState> {
        if plugin.kind() != PluginKind::Mcp {
            return None;
        }
        Some(
            self.deps
                .restart
                .execute(RestartPluginServerServiceRequest { plugin })
                .await
                .state,
        )
    }
}

#[cfg(test)]
#[path = "install_plugin_use_case_tests.rs"]
mod tests;

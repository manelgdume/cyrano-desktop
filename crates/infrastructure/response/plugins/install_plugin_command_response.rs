use crate::response::PluginResponse;
use cyrano_application::response::InstallPluginUseCaseResponse;

/// Output of [`install_plugin_command`](crate::commands::plugins::install_plugin_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct InstallPluginCommandResponse {
    pub plugin: PluginResponse,
}

impl From<InstallPluginUseCaseResponse> for InstallPluginCommandResponse {
    fn from(response: InstallPluginUseCaseResponse) -> Self {
        Self {
            plugin: response.plugin.into(),
        }
    }
}

use crate::response::PluginResponse;
use cyrano_application::response::ListPluginsUseCaseResponse;

/// Output of [`list_plugins_command`](crate::commands::plugins::list_plugins_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListPluginsCommandResponse {
    pub plugins: Vec<PluginResponse>,
}

impl From<ListPluginsUseCaseResponse> for ListPluginsCommandResponse {
    fn from(response: ListPluginsUseCaseResponse) -> Self {
        Self {
            plugins: response.plugins.into_iter().map(Into::into).collect(),
        }
    }
}

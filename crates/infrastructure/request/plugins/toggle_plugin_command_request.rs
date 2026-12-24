/// Input of [`toggle_plugin_command`](crate::commands::plugins::toggle_plugin_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TogglePluginCommandRequest {
    pub plugin_id: String,
    pub enabled: bool,
}

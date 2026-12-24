/// Input of [`restart_plugin_command`](crate::commands::plugins::restart_plugin_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RestartPluginCommandRequest {
    pub plugin_id: String,
}

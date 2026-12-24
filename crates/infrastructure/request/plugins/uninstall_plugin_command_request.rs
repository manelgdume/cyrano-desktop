/// Input of [`uninstall_plugin_command`](crate::commands::plugins::uninstall_plugin_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UninstallPluginCommandRequest {
    pub plugin_id: String,
}

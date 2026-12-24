use crate::request::{PluginSpecRequest, SecretValueRequest};

/// Input of [`install_plugin_command`](crate::commands::plugins::install_plugin_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct InstallPluginCommandRequest {
    pub name: String,
    pub description: String,
    pub spec: PluginSpecRequest,
    /// The catalog entry it comes from, if any.
    pub source: Option<String>,
    /// Values of the names in the transport's `secrets`.
    #[serde(default)]
    pub secrets: Vec<SecretValueRequest>,
}

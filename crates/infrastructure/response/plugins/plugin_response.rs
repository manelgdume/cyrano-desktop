use crate::response::{McpServerResponse, PluginSpecResponse};
use cyrano_application::services::PluginStatus;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PluginResponse {
    pub id: String,
    pub name: String,
    pub description: String,
    pub spec: PluginSpecResponse,
    pub enabled: bool,
    pub source: Option<String>,
    /// What the names of its tools are like, for a hook about them.
    pub tool_pattern: Option<String>,
    pub server: Option<McpServerResponse>,
}

impl From<PluginStatus> for PluginResponse {
    fn from(status: PluginStatus) -> Self {
        Self {
            id: status.plugin.id.to_string(),
            tool_pattern: status.plugin.tool_pattern(),
            name: status.plugin.name,
            description: status.plugin.description,
            spec: status.plugin.spec.into(),
            enabled: status.plugin.enabled,
            source: status.plugin.source,
            server: status.server.map(Into::into),
        }
    }
}

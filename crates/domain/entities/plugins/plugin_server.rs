use crate::entities::{PluginId, ServerState};

/// The MCP server of a plugin and how it is doing.
#[derive(Debug, Clone, PartialEq)]
pub struct PluginServer {
    pub plugin_id: PluginId,
    pub state: ServerState,
}

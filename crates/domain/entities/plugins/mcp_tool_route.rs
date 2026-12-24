use crate::entities::PluginId;

/// Which plugin, and which of its MCP tools, a tool name exposed to the model stands for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpToolRoute {
    /// `mcp__<plugin>__<tool>`.
    pub name: String,
    pub plugin_id: PluginId,
    pub tool: String,
}

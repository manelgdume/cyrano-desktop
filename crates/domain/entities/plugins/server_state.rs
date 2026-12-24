use crate::entities::ToolSpec;

/// Connection state of a plugin's MCP server.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ServerState {
    pub connected: bool,
    pub tools: Vec<ToolSpec>,
    pub error: Option<String>,
}

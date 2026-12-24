/// What an MCP tool returned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct McpCallResult {
    pub content: String,
    pub is_error: bool,
}

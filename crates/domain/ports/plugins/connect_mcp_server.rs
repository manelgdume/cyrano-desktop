use crate::entities::{PluginId, ToolSpec};
use crate::exceptions::PluginResult;
use crate::value_objects::McpTransport;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct ConnectMcpServerInput<'a> {
    pub id: PluginId,
    pub transport: &'a McpTransport,
}

/// Starts (or reconnects) a plugin's MCP server and lists its tools.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ConnectMcpServer: Send + Sync {
    async fn execute<'a>(&self, input: ConnectMcpServerInput<'a>) -> PluginResult<Vec<ToolSpec>>;
}

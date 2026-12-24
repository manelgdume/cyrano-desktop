use crate::entities::{McpCallResult, PluginId};
use crate::exceptions::PluginResult;
use async_trait::async_trait;
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct CallMcpToolInput<'a> {
    pub id: PluginId,
    pub tool: &'a str,
    pub arguments: Value,
}

/// Calls a tool of a plugin's MCP server.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait CallMcpTool: Send + Sync {
    async fn execute<'a>(&self, input: CallMcpToolInput<'a>) -> PluginResult<McpCallResult>;
}

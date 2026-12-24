use crate::entities::PluginId;
use async_trait::async_trait;

/// Stops a plugin's MCP server.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait DisconnectMcpServer: Send + Sync {
    async fn execute(&self, id: PluginId);
}

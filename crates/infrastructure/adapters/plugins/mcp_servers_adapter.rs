use crate::clients::mcp::McpClient;
use async_trait::async_trait;
use cyrano_domain::entities::{McpCallResult, PluginId, ToolSpec};
use cyrano_domain::exceptions::PluginResult;
use cyrano_domain::ports::{
    CallMcpTool, CallMcpToolInput, ConnectMcpServer, ConnectMcpServerInput, DisconnectMcpServer,
};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

/// The MCP servers of the plugins, each connected until it is asked not to be.
#[derive(Default)]
pub struct McpServersAdapter {
    clients: Mutex<HashMap<PluginId, Arc<McpClient>>>,
}

impl McpServersAdapter {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl ConnectMcpServer for McpServersAdapter {
    async fn execute<'a>(&self, input: ConnectMcpServerInput<'a>) -> PluginResult<Vec<ToolSpec>> {
        let ConnectMcpServerInput { id, transport } = input;
        DisconnectMcpServer::execute(self, id).await;
        let client = McpClient::connect(transport).await?;
        let tools = client.list_tools().await?;
        self.clients.lock().await.insert(id, Arc::new(client));
        Ok(tools)
    }
}

#[async_trait]
impl CallMcpTool for McpServersAdapter {
    async fn execute<'a>(&self, input: CallMcpToolInput<'a>) -> PluginResult<McpCallResult> {
        let CallMcpToolInput { id, tool, arguments } = input;
        let client = self.clients.lock().await.get(&id).cloned();
        client
            .ok_or_else(|| McpClient::failure("server not connected"))?
            .call_tool(tool, arguments)
            .await
    }
}

#[async_trait]
impl DisconnectMcpServer for McpServersAdapter {
    async fn execute(&self, id: PluginId) {
        // A server that runs here stops when its client is dropped.
        self.clients.lock().await.remove(&id);
    }
}

#[cfg(test)]
#[path = "mcp_servers_adapter_tests.rs"]
mod tests;

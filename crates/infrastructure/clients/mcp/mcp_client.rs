//! A small Model Context Protocol client: `initialize`, `tools/list`, `tools/call`,
//! over stdio (newline-delimited JSON-RPC) or streamable HTTP.

use super::mcp_http_connection::McpHttpConnection;
use super::mcp_stdio_connection::McpStdioConnection;
use super::mcp_wire::{ListedTool, ToolPage, ToolResult};
use cyrano_domain::entities::{McpCallResult, ToolSpec};
use cyrano_domain::exceptions::{PluginError, PluginResult};
use cyrano_domain::value_objects::McpTransport;
use cyrano_shared::json::Lenient;
use serde_json::{json, Value};
use std::time::Duration;

/// Talks to one MCP server. Dropping it stops a server that runs here.
pub(crate) struct McpClient {
    connection: Connection,
}

enum Connection {
    Stdio(Box<McpStdioConnection>),
    Http(McpHttpConnection),
}

impl McpClient {
    pub(super) const PROTOCOL_VERSION: &str = "2025-06-18";
    const INIT_TIMEOUT: Duration = Duration::from_secs(30);
    const CALL_TIMEOUT: Duration = Duration::from_secs(300);
    /// Listing stops past this many.
    const MAX_TOOLS: usize = 500;

    /// Starts or reaches the server and introduces the app to it.
    pub(crate) async fn connect(transport: &McpTransport) -> PluginResult<Self> {
        let connection = match transport {
            McpTransport::Stdio {
                command, args, env, ..
            } => Connection::Stdio(Box::new(McpStdioConnection::spawn(command, args, env).await?)),
            McpTransport::Http { url, headers, .. } => {
                Connection::Http(McpHttpConnection::new(url, headers)?)
            }
        };
        let client = Self { connection };
        client.initialize().await?;
        Ok(client)
    }

    /// Every page of the server's tools, up to about [`Self::MAX_TOOLS`] of them.
    pub(crate) async fn list_tools(&self) -> PluginResult<Vec<ToolSpec>> {
        let mut tools = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let params = match &cursor {
                Some(cursor) => json!({ "cursor": cursor }),
                None => json!({}),
            };
            let page = self.request("tools/list", params, Self::INIT_TIMEOUT).await?;
            let page: ToolPage = Lenient::read(&page);
            tools.extend(page.tools.iter().filter_map(ListedTool::spec));
            cursor = page.next_cursor.0;
            if cursor.is_none() || tools.len() > Self::MAX_TOOLS {
                return Ok(tools);
            }
        }
    }

    pub(crate) async fn call_tool(&self, tool: &str, arguments: Value) -> PluginResult<McpCallResult> {
        let params = json!({"name": tool, "arguments": arguments});
        let result = self.request("tools/call", params, Self::CALL_TIMEOUT).await?;
        Ok(ToolResult::read(&result))
    }

    pub(crate) fn failure(reason: impl std::fmt::Display) -> PluginError {
        PluginError::server_failed(format!("MCP: {reason}"))
    }

    async fn initialize(&self) -> PluginResult<()> {
        let params = json!({
            "protocolVersion": Self::PROTOCOL_VERSION,
            "capabilities": {},
            "clientInfo": {"name": "cyrano", "version": env!("CARGO_PKG_VERSION")}
        });
        self.request("initialize", params, Self::INIT_TIMEOUT).await?;
        self.notify("notifications/initialized").await
    }

    async fn request(&self, method: &str, params: Value, timeout: Duration) -> PluginResult<Value> {
        match &self.connection {
            Connection::Stdio(connection) => connection.request(method, params, timeout).await,
            Connection::Http(connection) => connection.request(method, params, timeout).await,
        }
    }

    async fn notify(&self, method: &str) -> PluginResult<()> {
        let message = json!({"jsonrpc": "2.0", "method": method});
        match &self.connection {
            Connection::Stdio(connection) => connection.write(&message).await,
            Connection::Http(connection) => connection.post(message, Self::INIT_TIMEOUT).await.map(|_| ()),
        }
    }
}

#[cfg(test)]
#[path = "mcp_client_tests.rs"]
mod tests;

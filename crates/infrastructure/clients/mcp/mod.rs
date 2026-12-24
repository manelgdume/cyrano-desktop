//! Servers that speak the Model Context Protocol.

mod mcp_client;
mod mcp_http_connection;
mod mcp_stdio_connection;
mod mcp_wire;

pub(crate) use mcp_client::McpClient;

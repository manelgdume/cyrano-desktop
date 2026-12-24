//! The official MCP Registry.

pub mod mcp_registry_client;
mod mcp_registry_wire;

pub use mcp_registry_client::*;
pub(crate) use mcp_registry_wire::{Argument, KeyValueInput, Package, Remote, ServerJson, ServerList};

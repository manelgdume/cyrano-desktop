use super::mcp_registry_entries::McpRegistryEntries;
use crate::clients::mcp_registry::McpRegistryClient;
use async_trait::async_trait;
use cyrano_domain::entities::CatalogPage;
use cyrano_domain::exceptions::PluginResult;
use cyrano_domain::ports::{SearchPluginRegistry, SearchPluginRegistryInput};
use std::sync::Arc;

/// What [`McpRegistryAdapter`] needs.
pub struct McpRegistryAdapterDeps {
    pub registry: Arc<McpRegistryClient>,
}

/// The MCP servers of the official registry that the app can install.
pub struct McpRegistryAdapter {
    deps: McpRegistryAdapterDeps,
}

impl McpRegistryAdapter {
    pub fn new(deps: McpRegistryAdapterDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl SearchPluginRegistry for McpRegistryAdapter {
    async fn execute<'a>(&self, input: SearchPluginRegistryInput<'a>) -> PluginResult<CatalogPage> {
        let SearchPluginRegistryInput { search, cursor } = input;
        let list = self.deps.registry.list_servers(search, cursor).await?;
        let next_cursor = list
            .metadata
            .next_cursor
            .clone()
            .filter(|cursor| !cursor.is_empty());
        Ok(CatalogPage {
            entries: McpRegistryEntries::read(list),
            next_cursor,
        })
    }
}

#[cfg(test)]
#[path = "mcp_registry_adapter_tests.rs"]
mod tests;

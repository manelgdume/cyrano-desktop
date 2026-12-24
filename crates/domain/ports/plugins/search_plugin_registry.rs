use crate::entities::CatalogPage;
use crate::exceptions::PluginResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct SearchPluginRegistryInput<'a> {
    /// Part of the name to look for.
    pub search: &'a str,
    /// Where the previous page ended.
    pub cursor: Option<&'a str>,
}

/// The MCP servers of the official registry, where anyone can publish one.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait SearchPluginRegistry: Send + Sync {
    async fn execute<'a>(&self, input: SearchPluginRegistryInput<'a>) -> PluginResult<CatalogPage>;
}

use crate::entities::{PluginId, PluginServer};
use crate::exceptions::StorageResult;
use async_trait::async_trait;

/// The MCP servers of plugins and how each is doing, while the app runs.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait PluginServerRepository: Send + Sync {
    async fn save(&self, server: &PluginServer) -> StorageResult<()>;
    async fn get(&self, plugin_id: PluginId) -> StorageResult<Option<PluginServer>>;
    async fn list(&self) -> StorageResult<Vec<PluginServer>>;
    /// `true` when there was one: of several that delete it at once, only one is told so.
    async fn delete(&self, plugin_id: PluginId) -> StorageResult<bool>;
}

use crate::entities::{McpToolRoute, PluginId};
use crate::exceptions::StorageResult;
use async_trait::async_trait;

/// Which plugin each MCP tool name exposed to the model belongs to, while the app runs.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait McpToolRouteRepository: Send + Sync {
    async fn save(&self, route: &McpToolRoute) -> StorageResult<()>;
    async fn get(&self, name: &str) -> StorageResult<Option<McpToolRoute>>;
    async fn delete_by_plugin(&self, plugin_id: PluginId) -> StorageResult<()>;
}

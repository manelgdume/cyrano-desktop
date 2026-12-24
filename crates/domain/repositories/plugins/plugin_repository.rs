use crate::entities::{Plugin, PluginId};
use crate::exceptions::StorageResult;
use async_trait::async_trait;

/// Installed plugins.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait PluginRepository: Send + Sync {
    async fn save(&self, plugin: &Plugin) -> StorageResult<()>;
    /// Oldest first.
    async fn list(&self) -> StorageResult<Vec<Plugin>>;
    /// Deletes the plugin with what sessions changed of it.
    async fn delete(&self, id: PluginId) -> StorageResult<()>;
}

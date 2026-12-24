use crate::entities::PluginId;
use crate::exceptions::PluginResult;
use async_trait::async_trait;

/// Deletes the files that came with a skill, if it has any.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait DeleteSkillFiles: Send + Sync {
    async fn execute(&self, id: PluginId) -> PluginResult<()>;
}

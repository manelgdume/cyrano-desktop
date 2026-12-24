use crate::entities::PluginId;
use crate::exceptions::PluginResult;
use async_trait::async_trait;

/// The text of a file that came with a skill.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ReadSkillFile: Send + Sync {
    async fn execute(&self, id: PluginId, path: &str) -> PluginResult<String>;
}

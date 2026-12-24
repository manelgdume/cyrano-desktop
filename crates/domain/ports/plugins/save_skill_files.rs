use crate::entities::{PluginId, SkillFile};
use crate::exceptions::PluginResult;
use async_trait::async_trait;

/// Keeps the files of a skill, in the place of those it had.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait SaveSkillFiles: Send + Sync {
    async fn execute(&self, id: PluginId, files: &[SkillFile]) -> PluginResult<()>;
}

use crate::entities::SkillPackage;
use crate::exceptions::PluginResult;
use crate::value_objects::SkillSource;
use async_trait::async_trait;

/// The skills a repository or a folder has, by path.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ReadSkillPackages: Send + Sync {
    async fn execute(&self, source: &SkillSource) -> PluginResult<Vec<SkillPackage>>;
}

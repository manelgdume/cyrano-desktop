use crate::entities::GitPaths;
use crate::exceptions::GitResult;
use async_trait::async_trait;

/// Unstages files.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait UnstageFiles: Send + Sync {
    async fn execute<'a>(&self, input: GitPaths<'a>) -> GitResult<()>;
}

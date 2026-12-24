use crate::entities::GitPaths;
use crate::exceptions::GitResult;
use async_trait::async_trait;

/// Throws away unstaged changes (and deletes untracked files).
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait DiscardFiles: Send + Sync {
    async fn execute<'a>(&self, input: GitPaths<'a>) -> GitResult<()>;
}

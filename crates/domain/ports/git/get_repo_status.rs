use crate::entities::RepoStatus;
use crate::exceptions::GitResult;
use async_trait::async_trait;

/// Branch, upstream and changed files.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait GetRepoStatus: Send + Sync {
    async fn execute(&self, dir: &str) -> GitResult<RepoStatus>;
}

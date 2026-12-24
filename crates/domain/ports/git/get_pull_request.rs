use crate::entities::PullRequest;
use crate::exceptions::GitResult;
use async_trait::async_trait;

/// The open (or latest) pull request of the directory's current branch.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait GetPullRequest: Send + Sync {
    async fn execute(&self, dir: &str) -> GitResult<Option<PullRequest>>;
}

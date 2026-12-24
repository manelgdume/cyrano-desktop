use crate::entities::GitRecord;
use crate::exceptions::GitResult;
use async_trait::async_trait;

/// The latest git commands that changed something or talked to a remote, oldest first.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ListGitOutput: Send + Sync {
    async fn execute(&self) -> GitResult<Vec<GitRecord>>;
}

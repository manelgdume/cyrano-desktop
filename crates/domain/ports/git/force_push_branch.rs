use crate::exceptions::GitResult;
use async_trait::async_trait;

/// Replaces the remote branch, unless it has commits never seen here.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ForcePushBranch: Send + Sync {
    async fn execute(&self, dir: &str) -> GitResult<()>;
}

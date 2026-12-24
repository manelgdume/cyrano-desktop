use crate::exceptions::GitResult;
use async_trait::async_trait;

/// Pushes the current branch, setting its upstream on the first push.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait PushBranch: Send + Sync {
    async fn execute(&self, dir: &str) -> GitResult<()>;
}

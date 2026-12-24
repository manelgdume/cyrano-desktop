use crate::exceptions::GitResult;
use async_trait::async_trait;

/// The branch pull requests target.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait GetDefaultBranch: Send + Sync {
    async fn execute(&self, dir: &str) -> GitResult<String>;
}

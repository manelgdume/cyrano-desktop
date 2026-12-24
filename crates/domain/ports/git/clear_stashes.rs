use crate::exceptions::GitResult;
use async_trait::async_trait;

/// Forgets every stash.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ClearStashes: Send + Sync {
    async fn execute(&self, dir: &str) -> GitResult<()>;
}

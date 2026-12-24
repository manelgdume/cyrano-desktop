use crate::entities::Remote;
use crate::exceptions::GitResult;
use async_trait::async_trait;

/// The remotes of the repository at `dir`.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ListRemotes: Send + Sync {
    async fn execute(&self, dir: &str) -> GitResult<Vec<Remote>>;
}

use crate::entities::Stash;
use crate::exceptions::GitResult;
use async_trait::async_trait;

/// The stashes of the repository, newest first.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ListStashes: Send + Sync {
    async fn execute(&self, dir: &str) -> GitResult<Vec<Stash>>;
}

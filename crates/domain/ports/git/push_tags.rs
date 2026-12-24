use crate::exceptions::GitResult;
use async_trait::async_trait;

/// Sends every tag to the branch's remote.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait PushTags: Send + Sync {
    async fn execute(&self, dir: &str) -> GitResult<()>;
}

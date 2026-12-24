use crate::entities::Tag;
use crate::exceptions::GitResult;
use async_trait::async_trait;

/// The tags of the repository at `dir`, newest first.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ListTags: Send + Sync {
    async fn execute(&self, dir: &str) -> GitResult<Vec<Tag>>;
}

use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct GetStashPatchInput<'a> {
    pub dir: &'a str,
    /// The stash's commit.
    pub id: &'a str,
}

/// A stash's changes as a unified patch, untracked files included.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait GetStashPatch: Send + Sync {
    async fn execute<'a>(&self, input: GetStashPatchInput<'a>) -> GitResult<String>;
}

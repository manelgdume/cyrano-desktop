use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct MergeBranchInput<'a> {
    pub dir: &'a str,
    pub branch: &'a str,
}

/// Merges a branch into the current one. A conflict leaves the merge half way.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait MergeBranch: Send + Sync {
    async fn execute<'a>(&self, input: MergeBranchInput<'a>) -> GitResult<()>;
}

use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct DeleteMergedBranchInput<'a> {
    pub repo: &'a str,
    pub branch: &'a str,
}

/// Deletes a branch whose commits are all in the checked-out one already (`git branch -d`);
/// a branch with work of its own stays and the call fails.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait DeleteMergedBranch: Send + Sync {
    async fn execute<'a>(&self, input: DeleteMergedBranchInput<'a>) -> GitResult<()>;
}

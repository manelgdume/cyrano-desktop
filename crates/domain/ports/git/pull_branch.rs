use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct PullBranchInput<'a> {
    pub dir: &'a str,
    /// Put the local commits on top of the remote's, instead of doing what git is set up to do.
    pub rebase: bool,
}

/// Brings in the commits of the branch's remote branch, keeping uncommitted changes.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait PullBranch: Send + Sync {
    async fn execute<'a>(&self, input: PullBranchInput<'a>) -> GitResult<()>;
}

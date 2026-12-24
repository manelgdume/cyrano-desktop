use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct SwitchBranchInput<'a> {
    pub dir: &'a str,
    pub branch: &'a str,
}

/// Checks out a local branch, keeping uncommitted changes.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait SwitchBranch: Send + Sync {
    async fn execute<'a>(&self, input: SwitchBranchInput<'a>) -> GitResult<()>;
}

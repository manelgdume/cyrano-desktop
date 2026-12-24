use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct RenameBranchInput<'a> {
    pub dir: &'a str,
    pub name: &'a str,
}

/// Renames the current branch.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait RenameBranch: Send + Sync {
    async fn execute<'a>(&self, input: RenameBranchInput<'a>) -> GitResult<()>;
}

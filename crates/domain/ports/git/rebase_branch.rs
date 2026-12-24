use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct RebaseBranchInput<'a> {
    pub dir: &'a str,
    pub onto: &'a str,
}

/// Moves the current branch's commits on top of another. A conflict leaves it half way.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait RebaseBranch: Send + Sync {
    async fn execute<'a>(&self, input: RebaseBranchInput<'a>) -> GitResult<()>;
}

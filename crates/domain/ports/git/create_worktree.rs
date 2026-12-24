use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct CreateWorktreeInput<'a> {
    pub repo: &'a str,
    pub path: &'a str,
    pub branch: &'a str,
    /// Commit a new branch starts from; `None` starts it from HEAD.
    pub start: Option<&'a str>,
}

/// Adds a worktree at `path` on `branch`, creating the branch from `start` (or HEAD) if needed.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait CreateWorktree: Send + Sync {
    async fn execute<'a>(&self, input: CreateWorktreeInput<'a>) -> GitResult<()>;
}

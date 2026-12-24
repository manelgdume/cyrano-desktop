use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct DeleteRemoteBranchInput<'a> {
    pub dir: &'a str,
    /// A remote-tracking branch (`origin/x`).
    pub branch: &'a str,
}

/// Deletes a branch from its remote.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait DeleteRemoteBranch: Send + Sync {
    async fn execute<'a>(&self, input: DeleteRemoteBranchInput<'a>) -> GitResult<()>;
}

use crate::entities::Commit;
use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct CreateCommitInput<'a> {
    pub dir: &'a str,
    pub message: &'a str,
    /// Add a `Signed-off-by` line.
    pub signoff: bool,
}

/// Commits what is staged.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait CreateCommit: Send + Sync {
    async fn execute<'a>(&self, input: CreateCommitInput<'a>) -> GitResult<Commit>;
}

use crate::exceptions::GitResult;
use crate::value_objects::Deletion;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct DeleteBranchInput<'a> {
    pub dir: &'a str,
    pub branch: &'a str,
    /// Delete it even so.
    pub force: bool,
}

/// Deletes a local branch; one with commits that are nowhere else is kept.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait DeleteBranch: Send + Sync {
    async fn execute<'a>(&self, input: DeleteBranchInput<'a>) -> GitResult<Deletion>;
}

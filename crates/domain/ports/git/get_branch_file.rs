use crate::entities::BranchFile;
use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct GetBranchFileInput<'a> {
    pub dir: &'a str,
    /// Local (`main`) or remote-tracking (`origin/main`).
    pub branch: &'a str,
    /// From `dir`.
    pub path: &'a str,
}

/// A file as a branch has it. It needs no checkout.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait GetBranchFile: Send + Sync {
    async fn execute<'a>(&self, input: GetBranchFileInput<'a>) -> GitResult<BranchFile>;
}

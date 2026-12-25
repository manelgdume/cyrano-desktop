use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct ListBranchFilesInput<'a> {
    pub dir: &'a str,
    /// Local (`main`) or remote-tracking (`origin/main`).
    pub branch: &'a str,
}

/// The files a branch has in the folder `dir`, with their paths from there. It needs no checkout.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ListBranchFiles: Send + Sync {
    async fn execute<'a>(&self, input: ListBranchFilesInput<'a>) -> GitResult<Vec<String>>;
}

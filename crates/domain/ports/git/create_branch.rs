use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct CreateBranchInput<'a> {
    pub dir: &'a str,
    pub branch: &'a str,
    /// Remote-tracking branch it starts from and follows; without it or `start`, the
    /// branch starts from the current commit.
    pub track: Option<&'a str>,
    /// Branch, tag or commit it starts from without following it.
    pub start: Option<&'a str>,
}

/// Creates a branch and checks it out, keeping uncommitted changes.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait CreateBranch: Send + Sync {
    async fn execute<'a>(&self, input: CreateBranchInput<'a>) -> GitResult<()>;
}

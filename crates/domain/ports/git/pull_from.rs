use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct PullFromInput<'a> {
    pub dir: &'a str,
    /// A remote-tracking branch (`origin/x`).
    pub branch: &'a str,
}

/// Brings in the commits of any remote branch.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait PullFrom: Send + Sync {
    async fn execute<'a>(&self, input: PullFromInput<'a>) -> GitResult<()>;
}

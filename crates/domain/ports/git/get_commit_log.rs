use crate::entities::Commit;
use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct GetCommitLogInput<'a> {
    pub dir: &'a str,
    pub limit: usize,
}

/// Newest commits first, across all local and remote branches.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait GetCommitLog: Send + Sync {
    async fn execute<'a>(&self, input: GetCommitLogInput<'a>) -> GitResult<Vec<Commit>>;
}

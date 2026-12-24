use crate::entities::Commit;
use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct AmendCommitInput<'a> {
    pub dir: &'a str,
    /// `None` keeps the commit's message.
    pub message: Option<&'a str>,
}

/// Adds what is staged to the last commit, replacing it.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait AmendCommit: Send + Sync {
    async fn execute<'a>(&self, input: AmendCommitInput<'a>) -> GitResult<Commit>;
}

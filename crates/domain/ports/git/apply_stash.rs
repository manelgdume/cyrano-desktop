use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct ApplyStashInput<'a> {
    pub dir: &'a str,
    /// The stash's commit.
    pub id: &'a str,
}

/// Brings a stash's changes back and keeps it.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ApplyStash: Send + Sync {
    async fn execute<'a>(&self, input: ApplyStashInput<'a>) -> GitResult<()>;
}

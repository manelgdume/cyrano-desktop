use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct PopStashInput<'a> {
    pub dir: &'a str,
    /// The stash's commit.
    pub id: &'a str,
}

/// Brings a stash's changes back and drops it; it is kept when they conflict.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait PopStash: Send + Sync {
    async fn execute<'a>(&self, input: PopStashInput<'a>) -> GitResult<()>;
}

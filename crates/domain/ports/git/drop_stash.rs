use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct DropStashInput<'a> {
    pub dir: &'a str,
    /// The stash's commit.
    pub id: &'a str,
}

/// Forgets a stash.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait DropStash: Send + Sync {
    async fn execute<'a>(&self, input: DropStashInput<'a>) -> GitResult<()>;
}

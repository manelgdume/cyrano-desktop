use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct CreateTagInput<'a> {
    pub dir: &'a str,
    pub name: &'a str,
    /// With one the tag is annotated.
    pub message: Option<&'a str>,
}

/// Tags the current commit.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait CreateTag: Send + Sync {
    async fn execute<'a>(&self, input: CreateTagInput<'a>) -> GitResult<()>;
}

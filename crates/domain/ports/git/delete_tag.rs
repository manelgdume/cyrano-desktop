use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct DeleteTagInput<'a> {
    pub dir: &'a str,
    pub name: &'a str,
}

/// Deletes a local tag.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait DeleteTag: Send + Sync {
    async fn execute<'a>(&self, input: DeleteTagInput<'a>) -> GitResult<()>;
}

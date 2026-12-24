use crate::exceptions::GitResult;
use crate::value_objects::RepoOperation;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct ContinueOperationInput<'a> {
    pub dir: &'a str,
    pub operation: RepoOperation,
}

/// Goes on with an operation that stopped at a conflict.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ContinueOperation: Send + Sync {
    async fn execute<'a>(&self, input: ContinueOperationInput<'a>) -> GitResult<()>;
}

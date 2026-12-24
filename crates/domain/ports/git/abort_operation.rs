use crate::exceptions::GitResult;
use crate::value_objects::RepoOperation;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct AbortOperationInput<'a> {
    pub dir: &'a str,
    pub operation: RepoOperation,
}

/// Puts everything back as it was before the operation.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait AbortOperation: Send + Sync {
    async fn execute<'a>(&self, input: AbortOperationInput<'a>) -> GitResult<()>;
}

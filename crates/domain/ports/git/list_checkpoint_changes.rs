use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct ListCheckpointChangesInput<'a> {
    pub dir: &'a str,
    /// The checkpoint to look from.
    pub from: &'a str,
    /// The checkpoint to look up to; `None` for the files as they are now.
    pub to: Option<&'a str>,
}

/// The files that were edited, created or deleted from one checkpoint to another, with their
/// path from the top of the working tree.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait ListCheckpointChanges: Send + Sync {
    async fn execute<'a>(&self, input: ListCheckpointChangesInput<'a>) -> GitResult<Vec<String>>;
}

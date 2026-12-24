use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct RestoreCheckpointFilesInput<'a> {
    pub dir: &'a str,
    pub name: &'a str,
    /// From the top of the working tree, as
    /// [`ListCheckpointChanges`](crate::ports::ListCheckpointChanges) gives them.
    pub paths: &'a [String],
}

/// Puts only these files back as they were at the checkpoint, unstaged: those that were not
/// there are deleted. The others and HEAD stay.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait RestoreCheckpointFiles: Send + Sync {
    async fn execute<'a>(&self, input: RestoreCheckpointFilesInput<'a>) -> GitResult<()>;
}

use crate::exceptions::GitResult;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy)]
pub struct SaveCheckpointInput<'a> {
    /// Folder inside the repository or worktree whose files are saved.
    pub dir: &'a str,
    /// [`CheckpointName`](crate::value_objects::CheckpointName).
    pub name: &'a str,
}

/// Saves every file of the working tree (untracked ones too, not ignored ones) as a hidden
/// checkpoint, without touching the working tree, the index or HEAD. An existing checkpoint
/// with that name is kept.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait SaveCheckpoint: Send + Sync {
    async fn execute<'a>(&self, input: SaveCheckpointInput<'a>) -> GitResult<()>;
}

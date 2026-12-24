/// What to do with the worktrees of a repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorktreeAction {
    /// Check `branch` out in a new folder; a branch that does not exist is created.
    Create { path: String, branch: String },
    /// Delete a worktree's folder. Without `force` it is kept if it has uncommitted changes.
    Delete { path: String, force: bool },
}

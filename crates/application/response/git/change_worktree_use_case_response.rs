use crate::response::RepoWorktree;

/// What [`ChangeWorktreeUseCase`](crate::use_cases::git::ChangeWorktreeUseCase) gives back.
pub struct ChangeWorktreeUseCaseResponse {
    /// The worktrees left, the repository's own folder first.
    pub worktrees: Vec<RepoWorktree>,
    /// The worktree was not deleted: it has uncommitted changes, or could not be read.
    pub kept: bool,
}

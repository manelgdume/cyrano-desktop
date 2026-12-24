use crate::response::RepoWorktree;

/// What [`ListWorktreesUseCase`](crate::use_cases::git::ListWorktreesUseCase) gives back.
pub struct ListWorktreesUseCaseResponse {
    /// The repository's own folder first.
    pub worktrees: Vec<RepoWorktree>,
}

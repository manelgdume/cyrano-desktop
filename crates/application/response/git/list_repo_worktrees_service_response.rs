use crate::response::RepoWorktree;

/// What [`ListRepoWorktreesService`](crate::services::ListRepoWorktreesService) gives back.
pub struct ListRepoWorktreesServiceResponse {
    /// The repository's own folder first.
    pub worktrees: Vec<RepoWorktree>,
}

use crate::response::RepoWorktreeResponse;
use cyrano_application::response::ChangeWorktreeUseCaseResponse;

/// Output of [`change_worktree_command`](crate::commands::git::change_worktree_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ChangeWorktreeCommandResponse {
    /// The repository's own folder first.
    pub worktrees: Vec<RepoWorktreeResponse>,
    /// The worktree was not deleted: it has uncommitted changes, or could not be read.
    pub kept: bool,
}

impl From<ChangeWorktreeUseCaseResponse> for ChangeWorktreeCommandResponse {
    fn from(response: ChangeWorktreeUseCaseResponse) -> Self {
        Self {
            worktrees: response.worktrees.into_iter().map(Into::into).collect(),
            kept: response.kept,
        }
    }
}

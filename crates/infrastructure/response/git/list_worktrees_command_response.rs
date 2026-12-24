use crate::response::RepoWorktreeResponse;
use cyrano_application::response::ListWorktreesUseCaseResponse;

/// Output of [`list_worktrees_command`](crate::commands::git::list_worktrees_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListWorktreesCommandResponse {
    /// The repository's own folder first.
    pub worktrees: Vec<RepoWorktreeResponse>,
}

impl From<ListWorktreesUseCaseResponse> for ListWorktreesCommandResponse {
    fn from(response: ListWorktreesUseCaseResponse) -> Self {
        Self {
            worktrees: response.worktrees.into_iter().map(Into::into).collect(),
        }
    }
}

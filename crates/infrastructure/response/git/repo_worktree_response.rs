use cyrano_application::response::RepoWorktree;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RepoWorktreeResponse {
    pub path: String,
    /// `null` when it is on a commit and no branch.
    pub branch: Option<String>,
    /// The repository's own folder.
    pub main: bool,
    /// The session whose agent works in it.
    pub session_id: Option<String>,
}

impl From<RepoWorktree> for RepoWorktreeResponse {
    fn from(repo_worktree: RepoWorktree) -> Self {
        Self {
            path: repo_worktree.worktree.path,
            branch: repo_worktree.worktree.branch,
            main: repo_worktree.worktree.main,
            session_id: repo_worktree.session_id.map(|id| id.to_string()),
        }
    }
}

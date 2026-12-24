use crate::request::WorktreeActionRequest;

/// Input of [`change_worktree_command`](crate::commands::git::change_worktree_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ChangeWorktreeCommandRequest {
    pub project_id: String,
    /// `None`: the project root, else that session's worktree.
    pub session_id: Option<String>,
    pub action: WorktreeActionRequest,
}

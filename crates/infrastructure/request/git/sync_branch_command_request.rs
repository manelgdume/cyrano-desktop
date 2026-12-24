use crate::request::SyncActionRequest;

/// Input of [`sync_branch_command`](crate::commands::git::sync_branch_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SyncBranchCommandRequest {
    pub project_id: String,
    /// `None`: the project root, else that session's worktree.
    pub session_id: Option<String>,
    pub action: SyncActionRequest,
}

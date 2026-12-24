use crate::request::BranchActionRequest;

/// Input of [`change_branch_command`](crate::commands::git::change_branch_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ChangeBranchCommandRequest {
    pub project_id: String,
    /// `None`: the project root, else that session's worktree.
    pub session_id: Option<String>,
    pub action: BranchActionRequest,
}

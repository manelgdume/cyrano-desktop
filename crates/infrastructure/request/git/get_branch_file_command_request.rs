/// Input of [`get_branch_file_command`](crate::commands::git::get_branch_file_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetBranchFileCommandRequest {
    pub project_id: String,
    /// `None`: the project root, else that session's worktree.
    pub session_id: Option<String>,
    pub branch: String,
    pub path: String,
}

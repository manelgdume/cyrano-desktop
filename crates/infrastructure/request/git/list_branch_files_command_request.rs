/// Input of [`list_branch_files_command`](crate::commands::git::list_branch_files_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListBranchFilesCommandRequest {
    pub project_id: String,
    /// `None`: the project root, else that session's worktree.
    pub session_id: Option<String>,
    pub branch: String,
}

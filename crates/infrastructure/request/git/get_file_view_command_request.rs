/// Input of [`get_file_view_command`](crate::commands::git::get_file_view_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetFileViewCommandRequest {
    pub project_id: String,
    /// `None`: the project root, else that session's worktree.
    pub session_id: Option<String>,
    pub path: String,
}

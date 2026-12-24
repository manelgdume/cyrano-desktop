/// Input of [`get_workdir_command`](crate::commands::git::get_workdir_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetWorkdirCommandRequest {
    pub project_id: String,
    /// `None`: the project root, else that session's worktree.
    pub session_id: Option<String>,
}

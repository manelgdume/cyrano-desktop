use crate::request::StageActionRequest;

/// Input of [`change_files_command`](crate::commands::git::change_files_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ChangeFilesCommandRequest {
    pub project_id: String,
    /// `None`: the project root, else that session's worktree.
    pub session_id: Option<String>,
    pub action: StageActionRequest,
    /// Empty means every changed file.
    pub paths: Vec<String>,
}

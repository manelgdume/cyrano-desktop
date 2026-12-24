use crate::request::TagActionRequest;

/// Input of [`change_tag_command`](crate::commands::git::change_tag_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ChangeTagCommandRequest {
    pub project_id: String,
    /// `None`: the project root, else that session's worktree.
    pub session_id: Option<String>,
    pub action: TagActionRequest,
}

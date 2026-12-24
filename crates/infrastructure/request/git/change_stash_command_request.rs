use crate::request::StashActionRequest;

/// Input of [`change_stash_command`](crate::commands::git::change_stash_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ChangeStashCommandRequest {
    pub project_id: String,
    /// `None`: the project root, else that session's worktree.
    pub session_id: Option<String>,
    pub action: StashActionRequest,
}

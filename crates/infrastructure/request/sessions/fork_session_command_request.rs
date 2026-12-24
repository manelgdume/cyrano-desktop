/// Input of [`fork_session_command`](crate::commands::sessions::fork_session_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ForkSessionCommandRequest {
    pub session_id: String,
    /// Fork from just before this prompt; `null` forks the whole session as it is.
    pub message_id: Option<String>,
}

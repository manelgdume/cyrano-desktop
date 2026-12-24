/// Input of [`rewind_session_command`](crate::commands::sessions::rewind_session_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RewindSessionCommandRequest {
    pub session_id: String,
    /// The prompt to go back to; it and everything after it are dropped.
    pub message_id: String,
}

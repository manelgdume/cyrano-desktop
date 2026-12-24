/// Input of [`get_session_history_command`](crate::commands::sessions::get_session_history_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetSessionHistoryCommandRequest {
    pub session_id: String,
}

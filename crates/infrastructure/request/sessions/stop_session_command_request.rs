/// Input of [`stop_session_command`](crate::commands::sessions::stop_session_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct StopSessionCommandRequest {
    pub session_id: String,
}

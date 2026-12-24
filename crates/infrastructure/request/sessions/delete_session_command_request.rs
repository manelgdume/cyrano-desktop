/// Input of [`delete_session_command`](crate::commands::sessions::delete_session_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DeleteSessionCommandRequest {
    pub session_id: String,
}

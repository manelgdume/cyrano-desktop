/// Input of [`archive_session_command`](crate::commands::sessions::archive_session_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveSessionCommandRequest {
    pub session_id: String,
}

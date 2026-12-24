/// Input of [`get_attachment_command`](crate::commands::sessions::get_attachment_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetAttachmentCommandRequest {
    pub session_id: String,
    pub attachment_id: String,
}

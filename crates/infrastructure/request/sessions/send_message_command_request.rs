use crate::request::NewAttachmentRequest;

/// Input of [`send_message_command`](crate::commands::sessions::send_message_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SendMessageCommandRequest {
    pub session_id: String,
    pub text: String,
    #[serde(default)]
    pub attachments: Vec<NewAttachmentRequest>,
}

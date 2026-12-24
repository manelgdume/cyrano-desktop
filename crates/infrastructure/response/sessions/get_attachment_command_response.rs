use base64::prelude::{Engine, BASE64_STANDARD};
use cyrano_application::response::GetAttachmentUseCaseResponse;

/// Output of [`get_attachment_command`](crate::commands::sessions::get_attachment_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetAttachmentCommandResponse {
    /// The contents, in base64.
    pub data: String,
}

impl From<GetAttachmentUseCaseResponse> for GetAttachmentCommandResponse {
    fn from(response: GetAttachmentUseCaseResponse) -> Self {
        Self {
            data: BASE64_STANDARD.encode(response.data),
        }
    }
}

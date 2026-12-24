use crate::response::MessageResponse;
use cyrano_application::response::SendMessageUseCaseResponse;

/// Output of [`send_message_command`](crate::commands::sessions::send_message_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SendMessageCommandResponse {
    pub message: MessageResponse,
}

impl From<SendMessageUseCaseResponse> for SendMessageCommandResponse {
    fn from(response: SendMessageUseCaseResponse) -> Self {
        Self {
            message: response.message.into(),
        }
    }
}

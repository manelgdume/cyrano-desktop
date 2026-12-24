use crate::response::{MessageResponse, PermissionRequestResponse, ToolCallResponse};
use cyrano_application::response::GetSessionHistoryUseCaseResponse;

/// Output of [`get_session_history_command`](crate::commands::sessions::get_session_history_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetSessionHistoryCommandResponse {
    pub messages: Vec<MessageResponse>,
    pub tool_calls: Vec<ToolCallResponse>,
    pub pending: Vec<PermissionRequestResponse>,
}

impl From<GetSessionHistoryUseCaseResponse> for GetSessionHistoryCommandResponse {
    fn from(response: GetSessionHistoryUseCaseResponse) -> Self {
        Self {
            messages: response.messages.into_iter().map(Into::into).collect(),
            tool_calls: response.tool_calls.into_iter().map(Into::into).collect(),
            pending: response.pending.into_iter().map(Into::into).collect(),
        }
    }
}

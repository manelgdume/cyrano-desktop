use crate::response::SessionOverviewResponse;
use cyrano_application::response::ListInboxUseCaseResponse;

/// Output of [`list_inbox_command`](crate::commands::sessions::list_inbox_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListInboxCommandResponse {
    pub sessions: Vec<SessionOverviewResponse>,
}

impl From<ListInboxUseCaseResponse> for ListInboxCommandResponse {
    fn from(response: ListInboxUseCaseResponse) -> Self {
        Self {
            sessions: response.sessions.into_iter().map(Into::into).collect(),
        }
    }
}

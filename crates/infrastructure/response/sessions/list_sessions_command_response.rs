use crate::response::SessionOverviewResponse;
use cyrano_application::response::ListSessionsUseCaseResponse;

/// Output of [`list_sessions_command`](crate::commands::sessions::list_sessions_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListSessionsCommandResponse {
    pub sessions: Vec<SessionOverviewResponse>,
}

impl From<ListSessionsUseCaseResponse> for ListSessionsCommandResponse {
    fn from(response: ListSessionsUseCaseResponse) -> Self {
        Self {
            sessions: response.sessions.into_iter().map(Into::into).collect(),
        }
    }
}

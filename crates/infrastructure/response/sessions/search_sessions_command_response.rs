use crate::response::SessionOverviewResponse;
use cyrano_application::response::SearchSessionsUseCaseResponse;

/// Output of [`search_sessions_command`](crate::commands::sessions::search_sessions_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SearchSessionsCommandResponse {
    pub sessions: Vec<SessionOverviewResponse>,
}

impl From<SearchSessionsUseCaseResponse> for SearchSessionsCommandResponse {
    fn from(response: SearchSessionsUseCaseResponse) -> Self {
        Self {
            sessions: response.sessions.into_iter().map(Into::into).collect(),
        }
    }
}

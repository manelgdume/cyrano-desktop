use crate::response::SessionResponse;
use cyrano_application::response::StartAgentSessionUseCaseResponse;

/// Output of [`start_agent_session_command`](crate::commands::sessions::start_agent_session_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct StartAgentSessionCommandResponse {
    pub session: SessionResponse,
}

impl From<StartAgentSessionUseCaseResponse> for StartAgentSessionCommandResponse {
    fn from(response: StartAgentSessionUseCaseResponse) -> Self {
        Self {
            session: response.session.into(),
        }
    }
}

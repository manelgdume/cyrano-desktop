use crate::response::SessionResponse;
use cyrano_application::response::ForkSessionUseCaseResponse;

/// Output of [`fork_session_command`](crate::commands::sessions::fork_session_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ForkSessionCommandResponse {
    pub session: SessionResponse,
    /// The prompt the fork was made before, for the new session's input.
    pub prompt: Option<String>,
    pub files_copied: bool,
}

impl From<ForkSessionUseCaseResponse> for ForkSessionCommandResponse {
    fn from(response: ForkSessionUseCaseResponse) -> Self {
        Self {
            session: response.session.into(),
            prompt: response.prompt,
            files_copied: response.files_copied,
        }
    }
}

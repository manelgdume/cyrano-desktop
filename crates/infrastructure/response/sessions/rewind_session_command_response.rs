use crate::response::SessionResponse;
use cyrano_application::response::RewindSessionUseCaseResponse;

/// Output of [`rewind_session_command`](crate::commands::sessions::rewind_session_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RewindSessionCommandResponse {
    pub session: SessionResponse,
    /// The dropped prompt, to edit and send again.
    pub prompt: String,
    pub files_restored: bool,
}

impl From<RewindSessionUseCaseResponse> for RewindSessionCommandResponse {
    fn from(response: RewindSessionUseCaseResponse) -> Self {
        Self {
            session: response.session.into(),
            prompt: response.prompt,
            files_restored: response.files_restored,
        }
    }
}

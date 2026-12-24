use crate::response::SessionResponse;
use cyrano_application::response::UpdateSessionUseCaseResponse;

/// Output of [`update_session_command`](crate::commands::sessions::update_session_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSessionCommandResponse {
    pub session: SessionResponse,
}

impl From<UpdateSessionUseCaseResponse> for UpdateSessionCommandResponse {
    fn from(response: UpdateSessionUseCaseResponse) -> Self {
        Self {
            session: response.session.into(),
        }
    }
}

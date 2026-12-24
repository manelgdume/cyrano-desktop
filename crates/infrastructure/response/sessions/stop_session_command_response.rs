use cyrano_application::response::StopSessionUseCaseResponse;

/// Output of [`stop_session_command`](crate::commands::sessions::stop_session_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct StopSessionCommandResponse {
    pub stopped: bool,
}

impl From<StopSessionUseCaseResponse> for StopSessionCommandResponse {
    fn from(response: StopSessionUseCaseResponse) -> Self {
        Self {
            stopped: response.stopped,
        }
    }
}

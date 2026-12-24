use crate::response::n32;
use cyrano_application::response::StopAllSessionsUseCaseResponse;

/// Output of [`stop_all_sessions_command`](crate::commands::sessions::stop_all_sessions_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct StopAllSessionsCommandResponse {
    pub stopped: u32,
}

impl From<StopAllSessionsUseCaseResponse> for StopAllSessionsCommandResponse {
    fn from(response: StopAllSessionsUseCaseResponse) -> Self {
        Self {
            stopped: n32(response.stopped as u64),
        }
    }
}

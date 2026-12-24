use crate::response::RemoteResponse;
use cyrano_application::response::ChangeRemoteUseCaseResponse;

/// Output of [`change_remote_command`](crate::commands::git::change_remote_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ChangeRemoteCommandResponse {
    pub remotes: Vec<RemoteResponse>,
    /// Why fetching from a new remote failed; it is added anyway.
    pub fetch_error: Option<String>,
}

impl From<ChangeRemoteUseCaseResponse> for ChangeRemoteCommandResponse {
    fn from(response: ChangeRemoteUseCaseResponse) -> Self {
        Self {
            remotes: response.remotes.into_iter().map(Into::into).collect(),
            fetch_error: response.fetch_error,
        }
    }
}

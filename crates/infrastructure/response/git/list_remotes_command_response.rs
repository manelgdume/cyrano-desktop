use crate::response::RemoteResponse;
use cyrano_application::response::ListRemotesUseCaseResponse;

/// Output of [`list_remotes_command`](crate::commands::git::list_remotes_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListRemotesCommandResponse {
    pub remotes: Vec<RemoteResponse>,
}

impl From<ListRemotesUseCaseResponse> for ListRemotesCommandResponse {
    fn from(response: ListRemotesUseCaseResponse) -> Self {
        Self {
            remotes: response.remotes.into_iter().map(Into::into).collect(),
        }
    }
}

use crate::response::RepoStatusResponse;
use cyrano_application::response::GetChangesUseCaseResponse;

/// Output of [`get_changes_command`](crate::commands::git::get_changes_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetChangesCommandResponse {
    pub status: Option<RepoStatusResponse>,
}

impl From<GetChangesUseCaseResponse> for GetChangesCommandResponse {
    fn from(response: GetChangesUseCaseResponse) -> Self {
        Self {
            status: response.status.map(Into::into),
        }
    }
}

use crate::response::RepoStatusResponse;
use cyrano_application::response::ChangeFilesUseCaseResponse;

/// Output of [`change_files_command`](crate::commands::git::change_files_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ChangeFilesCommandResponse {
    pub status: RepoStatusResponse,
}

impl From<ChangeFilesUseCaseResponse> for ChangeFilesCommandResponse {
    fn from(response: ChangeFilesUseCaseResponse) -> Self {
        Self {
            status: response.status.into(),
        }
    }
}

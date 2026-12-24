use crate::response::FilePatchResponse;
use cyrano_application::response::GetStashUseCaseResponse;

/// Output of [`get_stash_command`](crate::commands::git::get_stash_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetStashCommandResponse {
    /// What it changes, file by file.
    pub files: Vec<FilePatchResponse>,
}

impl From<GetStashUseCaseResponse> for GetStashCommandResponse {
    fn from(response: GetStashUseCaseResponse) -> Self {
        Self {
            files: response.files.into_iter().map(Into::into).collect(),
        }
    }
}

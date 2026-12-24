use cyrano_application::response::ListFilesUseCaseResponse;

/// Output of [`list_files_command`](crate::commands::git::list_files_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListFilesCommandResponse {
    pub files: Vec<String>,
}

impl From<ListFilesUseCaseResponse> for ListFilesCommandResponse {
    fn from(response: ListFilesUseCaseResponse) -> Self {
        Self {
            files: response.files,
        }
    }
}

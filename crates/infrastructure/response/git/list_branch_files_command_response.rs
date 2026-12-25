use cyrano_application::response::ListBranchFilesUseCaseResponse;

/// Output of [`list_branch_files_command`](crate::commands::git::list_branch_files_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListBranchFilesCommandResponse {
    pub files: Vec<String>,
}

impl From<ListBranchFilesUseCaseResponse> for ListBranchFilesCommandResponse {
    fn from(response: ListBranchFilesUseCaseResponse) -> Self {
        Self {
            files: response.files,
        }
    }
}

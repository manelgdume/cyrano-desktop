use cyrano_application::response::GetBranchFileUseCaseResponse;

/// Output of [`get_branch_file_command`](crate::commands::git::get_branch_file_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetBranchFileCommandResponse {
    /// `None` when the branch does not have the file, or it is binary.
    pub text: Option<String>,
    pub binary: bool,
}

impl From<GetBranchFileUseCaseResponse> for GetBranchFileCommandResponse {
    fn from(response: GetBranchFileUseCaseResponse) -> Self {
        Self {
            text: response.file.text,
            binary: response.file.binary,
        }
    }
}

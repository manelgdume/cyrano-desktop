use cyrano_application::response::CloneRepositoryUseCaseResponse;

/// Output of [`clone_repository_command`](crate::commands::git::clone_repository_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CloneRepositoryCommandResponse {
    /// The new folder.
    pub path: String,
}

impl From<CloneRepositoryUseCaseResponse> for CloneRepositoryCommandResponse {
    fn from(response: CloneRepositoryUseCaseResponse) -> Self {
        Self { path: response.path }
    }
}

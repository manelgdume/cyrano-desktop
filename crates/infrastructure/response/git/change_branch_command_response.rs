use crate::response::RepoStatusResponse;
use cyrano_application::response::ChangeBranchUseCaseResponse;

/// Output of [`change_branch_command`](crate::commands::git::change_branch_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ChangeBranchCommandResponse {
    pub status: RepoStatusResponse,
    /// The branch was not deleted: it has commits that are nowhere else.
    pub kept: bool,
}

impl From<ChangeBranchUseCaseResponse> for ChangeBranchCommandResponse {
    fn from(response: ChangeBranchUseCaseResponse) -> Self {
        Self {
            status: response.status.into(),
            kept: response.kept,
        }
    }
}

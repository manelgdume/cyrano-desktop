use crate::response::BranchResponse;
use cyrano_application::response::ListBranchesUseCaseResponse;

/// Output of [`list_branches_command`](crate::commands::git::list_branches_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListBranchesCommandResponse {
    /// The checked-out branch first; empty when the project is not a git repository.
    pub branches: Vec<BranchResponse>,
}

impl From<ListBranchesUseCaseResponse> for ListBranchesCommandResponse {
    fn from(response: ListBranchesUseCaseResponse) -> Self {
        Self {
            branches: response.branches.into_iter().map(Into::into).collect(),
        }
    }
}

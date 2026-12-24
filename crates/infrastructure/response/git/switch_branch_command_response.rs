use crate::response::RepoStatusResponse;
use cyrano_application::response::SwitchBranchUseCaseResponse;

/// Output of [`switch_branch_command`](crate::commands::git::switch_branch_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SwitchBranchCommandResponse {
    pub status: RepoStatusResponse,
}

impl From<SwitchBranchUseCaseResponse> for SwitchBranchCommandResponse {
    fn from(response: SwitchBranchUseCaseResponse) -> Self {
        Self {
            status: response.status.into(),
        }
    }
}

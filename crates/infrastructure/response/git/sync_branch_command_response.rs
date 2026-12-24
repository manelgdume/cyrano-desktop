use crate::response::RepoStatusResponse;
use cyrano_application::response::SyncBranchUseCaseResponse;

/// Output of [`sync_branch_command`](crate::commands::git::sync_branch_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SyncBranchCommandResponse {
    pub status: RepoStatusResponse,
}

impl From<SyncBranchUseCaseResponse> for SyncBranchCommandResponse {
    fn from(response: SyncBranchUseCaseResponse) -> Self {
        Self {
            status: response.status.into(),
        }
    }
}

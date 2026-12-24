use crate::response::{RepoStatusResponse, StashResponse};
use cyrano_application::response::ChangeStashUseCaseResponse;

/// Output of [`change_stash_command`](crate::commands::git::change_stash_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ChangeStashCommandResponse {
    pub status: RepoStatusResponse,
    /// Newest first.
    pub stashes: Vec<StashResponse>,
}

impl From<ChangeStashUseCaseResponse> for ChangeStashCommandResponse {
    fn from(response: ChangeStashUseCaseResponse) -> Self {
        Self {
            status: response.status.into(),
            stashes: response.stashes.into_iter().map(Into::into).collect(),
        }
    }
}

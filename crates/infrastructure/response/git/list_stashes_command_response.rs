use crate::response::StashResponse;
use cyrano_application::response::ListStashesUseCaseResponse;

/// Output of [`list_stashes_command`](crate::commands::git::list_stashes_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListStashesCommandResponse {
    /// Newest first.
    pub stashes: Vec<StashResponse>,
}

impl From<ListStashesUseCaseResponse> for ListStashesCommandResponse {
    fn from(response: ListStashesUseCaseResponse) -> Self {
        Self {
            stashes: response.stashes.into_iter().map(Into::into).collect(),
        }
    }
}

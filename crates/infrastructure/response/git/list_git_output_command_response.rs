use crate::response::GitRecordResponse;
use cyrano_application::response::ListGitOutputUseCaseResponse;

/// Output of [`list_git_output_command`](crate::commands::git::list_git_output_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListGitOutputCommandResponse {
    /// Oldest first.
    pub records: Vec<GitRecordResponse>,
}

impl From<ListGitOutputUseCaseResponse> for ListGitOutputCommandResponse {
    fn from(response: ListGitOutputUseCaseResponse) -> Self {
        Self {
            records: response.records.into_iter().map(Into::into).collect(),
        }
    }
}

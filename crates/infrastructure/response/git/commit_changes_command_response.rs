use crate::response::CommitResponse;
use cyrano_application::response::CommitChangesUseCaseResponse;

/// Output of [`commit_changes_command`](crate::commands::git::commit_changes_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CommitChangesCommandResponse {
    pub commit: CommitResponse,
    /// Why the push after the commit failed; the commit was made.
    pub push_error: Option<String>,
}

impl From<CommitChangesUseCaseResponse> for CommitChangesCommandResponse {
    fn from(response: CommitChangesUseCaseResponse) -> Self {
        Self {
            commit: response.commit.into(),
            push_error: response.push_error,
        }
    }
}

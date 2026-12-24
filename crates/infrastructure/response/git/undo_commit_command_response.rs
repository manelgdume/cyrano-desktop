use crate::response::RepoStatusResponse;
use cyrano_application::response::UndoCommitUseCaseResponse;

/// Output of [`undo_commit_command`](crate::commands::git::undo_commit_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UndoCommitCommandResponse {
    /// Message of the commit taken back.
    pub message: String,
    pub status: RepoStatusResponse,
}

impl From<UndoCommitUseCaseResponse> for UndoCommitCommandResponse {
    fn from(response: UndoCommitUseCaseResponse) -> Self {
        Self {
            message: response.message,
            status: response.status.into(),
        }
    }
}

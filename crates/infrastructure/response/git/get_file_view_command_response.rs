use crate::response::FileDiffResponse;
use cyrano_application::response::GetFileViewUseCaseResponse;

/// Output of [`get_file_view_command`](crate::commands::git::get_file_view_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetFileViewCommandResponse {
    pub path: String,
    pub head: Option<String>,
    pub index: Option<String>,
    pub worktree: Option<String>,
    pub binary: bool,
    pub staged: FileDiffResponse,
    pub unstaged: FileDiffResponse,
}

impl From<GetFileViewUseCaseResponse> for GetFileViewCommandResponse {
    fn from(response: GetFileViewUseCaseResponse) -> Self {
        Self {
            path: response.path,
            head: response.versions.head,
            index: response.versions.index,
            worktree: response.versions.worktree,
            binary: response.versions.binary,
            staged: response.staged.into(),
            unstaged: response.unstaged.into(),
        }
    }
}

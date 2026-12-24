use crate::response::RepoStatusResponse;
use cyrano_application::response::ResolveOperationUseCaseResponse;

/// Output of [`resolve_operation_command`](crate::commands::git::resolve_operation_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ResolveOperationCommandResponse {
    pub status: RepoStatusResponse,
}

impl From<ResolveOperationUseCaseResponse> for ResolveOperationCommandResponse {
    fn from(response: ResolveOperationUseCaseResponse) -> Self {
        Self {
            status: response.status.into(),
        }
    }
}

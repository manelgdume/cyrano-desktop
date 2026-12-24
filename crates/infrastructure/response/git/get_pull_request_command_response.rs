use crate::response::PullRequestResponse;
use cyrano_application::response::GetPullRequestUseCaseResponse;

/// Output of [`get_pull_request_command`](crate::commands::git::get_pull_request_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GetPullRequestCommandResponse {
    pub pull_request: Option<PullRequestResponse>,
}

impl From<GetPullRequestUseCaseResponse> for GetPullRequestCommandResponse {
    fn from(response: GetPullRequestUseCaseResponse) -> Self {
        Self {
            pull_request: response.pull_request.map(Into::into),
        }
    }
}

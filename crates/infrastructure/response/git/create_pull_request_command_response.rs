use crate::response::PullRequestResponse;
use cyrano_application::response::CreatePullRequestUseCaseResponse;

/// Output of [`create_pull_request_command`](crate::commands::git::create_pull_request_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CreatePullRequestCommandResponse {
    pub pull_request: PullRequestResponse,
}

impl From<CreatePullRequestUseCaseResponse> for CreatePullRequestCommandResponse {
    fn from(response: CreatePullRequestUseCaseResponse) -> Self {
        Self {
            pull_request: response.pull_request.into(),
        }
    }
}

use crate::response::n32;
use cyrano_domain::entities::PullRequest;
use cyrano_domain::value_objects::PullRequestState;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PullRequestResponse {
    pub number: u32,
    pub url: String,
    pub title: String,
    /// open, draft, merged, closed
    pub state: String,
}

impl From<PullRequest> for PullRequestResponse {
    fn from(pull_request: PullRequest) -> Self {
        Self {
            number: n32(pull_request.number),
            url: pull_request.url,
            title: pull_request.title,
            state: match pull_request.state {
                PullRequestState::Open => "open",
                PullRequestState::Draft => "draft",
                PullRequestState::Merged => "merged",
                PullRequestState::Closed => "closed",
            }
            .into(),
        }
    }
}

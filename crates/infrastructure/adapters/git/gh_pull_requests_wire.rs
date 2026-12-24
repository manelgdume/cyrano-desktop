//! What `gh` says of a pull request.

use cyrano_domain::entities::PullRequest;
use cyrano_domain::value_objects::PullRequestState;
use cyrano_shared::json::Lenient;
use serde::Deserialize;

/// The fields asked of `gh pr view`.
#[derive(Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub(super) struct ViewedPullRequest {
    number: Lenient<Option<u64>>,
    url: Lenient<Option<String>>,
    title: Lenient<String>,
    state: Lenient<Option<String>>,
    is_draft: Lenient<bool>,
}

impl ViewedPullRequest {
    /// Its fields, as `gh` names them.
    pub(super) const FIELDS: &str = "number,url,title,state,isDraft";

    /// `None` when `gh` left out what identifies it.
    pub(super) fn into_pull_request(self) -> Option<PullRequest> {
        let state = match (self.state.as_deref()?, *self.is_draft) {
            ("OPEN", true) => PullRequestState::Draft,
            ("OPEN", false) => PullRequestState::Open,
            ("MERGED", _) => PullRequestState::Merged,
            _ => PullRequestState::Closed,
        };
        Some(PullRequest {
            number: self.number.0?,
            url: self.url.0?,
            title: self.title.0,
            state,
        })
    }
}

#[cfg(test)]
#[path = "gh_pull_requests_wire_tests.rs"]
mod tests;

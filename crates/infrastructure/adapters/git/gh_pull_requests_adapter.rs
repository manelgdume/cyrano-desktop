use super::gh_pull_requests_wire::ViewedPullRequest;
use crate::clients::github::GhClient;
use async_trait::async_trait;
use cyrano_domain::entities::PullRequest;
use cyrano_domain::exceptions::{GitError, GitResult};
use cyrano_domain::ports::{CreatePullRequest, CreatePullRequestInput, GetPullRequest};
use cyrano_shared::json::Lenient;
use std::sync::Arc;

/// What [`GhPullRequestsAdapter`] needs.
pub struct GhPullRequestsAdapterDeps {
    pub gh: Arc<GhClient>,
}

/// Pull requests, through the GitHub CLI. No test covers it: it needs GitHub. What `gh` says
/// is read in `gh_pull_requests_wire.rs`, which has its own.
pub struct GhPullRequestsAdapter {
    deps: GhPullRequestsAdapterDeps,
}

impl GhPullRequestsAdapter {
    pub fn new(deps: GhPullRequestsAdapterDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl CreatePullRequest for GhPullRequestsAdapter {
    async fn execute<'a>(&self, input: CreatePullRequestInput<'a>) -> GitResult<PullRequest> {
        let CreatePullRequestInput {
            dir,
            base,
            title,
            body,
        } = input;
        let args = ["pr", "create", "--base", base, "--title", title, "--body", body];
        self.deps.gh.run(dir, &args).await?.into_text("gh pr create")?;
        GetPullRequest::execute(self, dir)
            .await?
            .ok_or_else(|| GitError::command_failed("pull request created but not found"))
    }
}

#[async_trait]
impl GetPullRequest for GhPullRequestsAdapter {
    async fn execute(&self, dir: &str) -> GitResult<Option<PullRequest>> {
        let args = ["pr", "view", "--json", ViewedPullRequest::FIELDS];
        let output = self.deps.gh.run(dir, &args).await?;
        if !output.ok {
            return Ok(None);
        }
        let reply = serde_json::from_slice(&output.stdout).map_err(GitError::command_failed)?;
        Ok(Lenient::<ViewedPullRequest>::read(&reply).into_pull_request())
    }
}

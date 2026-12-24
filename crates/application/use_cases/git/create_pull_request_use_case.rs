use crate::request::{
    AnnounceChangesServiceRequest, CreatePullRequestUseCaseRequest, ResolveRepoDirServiceRequest,
};
use crate::response::CreatePullRequestUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{AnnounceChangesService, ResolveRepoDirService};
use cyrano_domain::exceptions::GitError;
use cyrano_domain::ports::{CreatePullRequest, CreatePullRequestInput, GetDefaultBranch, PushBranch};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`CreatePullRequestUseCase`] needs.
pub struct CreatePullRequestUseCaseDeps {
    pub dir: Arc<ResolveRepoDirService>,
    pub announce: Arc<AnnounceChangesService>,
    pub get_default_branch: Arc<dyn GetDefaultBranch>,
    pub push: Arc<dyn PushBranch>,
    pub create_pull_request: Arc<dyn CreatePullRequest>,
}

/// "Create pull request": pushes the branch, then opens the PR against the default branch.
pub struct CreatePullRequestUseCase {
    deps: CreatePullRequestUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl CreatePullRequestUseCase {
    pub fn new(deps: CreatePullRequestUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        input: CreatePullRequestUseCaseRequest,
    ) -> Result<CreatePullRequestUseCaseResponse, DomainError> {
        let title = input.title.trim();
        if title.is_empty() {
            return Err(GitError::InvalidValue {
                field: "pull_request.title",
                reason: "must not be empty".into(),
            }
            .into());
        }
        let dir = self
            .deps
            .dir
            .execute(ResolveRepoDirServiceRequest { target: input.target })
            .await?;
        let base = self.deps.get_default_branch.execute(&dir.dir).await?;
        self.deps.push.execute(&dir.dir).await?;
        let opened = self
            .deps
            .create_pull_request
            .execute(CreatePullRequestInput {
                dir: &dir.dir,
                base: &base,
                title,
                body: &input.body,
            })
            .await;
        // Also without a pull request: the branch was pushed.
        self.deps
            .announce
            .execute(AnnounceChangesServiceRequest { target: input.target });
        Ok(CreatePullRequestUseCaseResponse {
            pull_request: opened?,
        })
    }
}

#[cfg(test)]
#[path = "create_pull_request_use_case_tests.rs"]
mod tests;

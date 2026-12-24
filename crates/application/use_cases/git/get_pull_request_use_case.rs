use crate::request::{GetPullRequestUseCaseRequest, ResolveGitDirServiceRequest};
use crate::response::GetPullRequestUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ResolveGitDirService;
use cyrano_domain::ports::{GetPullRequest, IsRepository};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`GetPullRequestUseCase`] needs.
pub struct GetPullRequestUseCaseDeps {
    pub dir: Arc<ResolveGitDirService>,
    pub is_repository: Arc<dyn IsRepository>,
    pub get_pull_request: Arc<dyn GetPullRequest>,
}

/// The PR badge: the open pull request of the target's branch, if any.
pub struct GetPullRequestUseCase {
    deps: GetPullRequestUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl GetPullRequestUseCase {
    pub fn new(deps: GetPullRequestUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: GetPullRequestUseCaseRequest,
    ) -> Result<GetPullRequestUseCaseResponse, DomainError> {
        let GetPullRequestUseCaseRequest { target } = request;
        let dir = self
            .deps
            .dir
            .execute(ResolveGitDirServiceRequest { target })
            .await?;
        if !self.deps.is_repository.execute(&dir.dir).await? {
            return Ok(GetPullRequestUseCaseResponse { pull_request: None });
        }
        // No remote or no `gh`: just no PR badge.
        Ok(GetPullRequestUseCaseResponse {
            pull_request: self.deps.get_pull_request.execute(&dir.dir).await.unwrap_or(None),
        })
    }
}

#[cfg(test)]
#[path = "get_pull_request_use_case_tests.rs"]
mod tests;

use crate::request::{GetGraphUseCaseRequest, ResolveGitDirServiceRequest};
use crate::response::GetGraphUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ResolveGitDirService;
use cyrano_domain::ports::{GetCommitLog, GetCommitLogInput, IsRepository};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`GetGraphUseCase`] needs.
pub struct GetGraphUseCaseDeps {
    pub dir: Arc<ResolveGitDirService>,
    pub is_repository: Arc<dyn IsRepository>,
    pub get_log: Arc<dyn GetCommitLog>,
}

/// The Graph tab: the latest commits. Empty when the folder is not a git repository.
pub struct GetGraphUseCase {
    deps: GetGraphUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl GetGraphUseCase {
    pub fn new(deps: GetGraphUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        input: GetGraphUseCaseRequest,
    ) -> Result<GetGraphUseCaseResponse, DomainError> {
        let dir = self
            .deps
            .dir
            .execute(ResolveGitDirServiceRequest { target: input.target })
            .await?;
        if !self.deps.is_repository.execute(&dir.dir).await? {
            return Ok(GetGraphUseCaseResponse { commits: Vec::new() });
        }
        self.deps
            .get_log
            .execute(GetCommitLogInput {
                dir: &dir.dir,
                limit: input.limit.clamp(1, 500),
            })
            .await
            .map_err(DomainError::from)
            .map(|commits| GetGraphUseCaseResponse { commits })
    }
}

#[cfg(test)]
#[path = "get_graph_use_case_tests.rs"]
mod tests;

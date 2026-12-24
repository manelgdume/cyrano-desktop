use crate::request::{GetChangesUseCaseRequest, ResolveGitDirServiceRequest};
use crate::response::GetChangesUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ResolveGitDirService;
use cyrano_domain::ports::{GetRepoStatus, IsRepository};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`GetChangesUseCase`] needs.
pub struct GetChangesUseCaseDeps {
    pub dir: Arc<ResolveGitDirService>,
    pub is_repository: Arc<dyn IsRepository>,
    pub get_status: Arc<dyn GetRepoStatus>,
}

/// The Changes tab. `None` when the folder is not a git repository.
pub struct GetChangesUseCase {
    deps: GetChangesUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl GetChangesUseCase {
    pub fn new(deps: GetChangesUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: GetChangesUseCaseRequest,
    ) -> Result<GetChangesUseCaseResponse, DomainError> {
        let GetChangesUseCaseRequest { target } = request;
        let dir = self
            .deps
            .dir
            .execute(ResolveGitDirServiceRequest { target })
            .await?;
        if !self.deps.is_repository.execute(&dir.dir).await? {
            return Ok(GetChangesUseCaseResponse { status: None });
        }
        self.deps
            .get_status
            .execute(&dir.dir)
            .await
            .map_err(DomainError::from)
            .map(Some)
            .map(|status| GetChangesUseCaseResponse { status })
    }
}

#[cfg(test)]
#[path = "get_changes_use_case_tests.rs"]
mod tests;

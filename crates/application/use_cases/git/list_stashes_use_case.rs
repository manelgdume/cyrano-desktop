use crate::request::{ListStashesUseCaseRequest, ResolveGitDirServiceRequest};
use crate::response::ListStashesUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ResolveGitDirService;
use cyrano_domain::ports::{IsRepository, ListStashes};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ListStashesUseCase`] needs.
pub struct ListStashesUseCaseDeps {
    pub dir: Arc<ResolveGitDirService>,
    pub is_repository: Arc<dyn IsRepository>,
    pub list_stashes: Arc<dyn ListStashes>,
}

/// The stashes of a repository, newest first. Its worktrees share them.
pub struct ListStashesUseCase {
    deps: ListStashesUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ListStashesUseCase {
    pub fn new(deps: ListStashesUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: ListStashesUseCaseRequest,
    ) -> Result<ListStashesUseCaseResponse, DomainError> {
        let ListStashesUseCaseRequest { target } = request;
        let dir = self
            .deps
            .dir
            .execute(ResolveGitDirServiceRequest { target })
            .await?
            .dir;
        if !self.deps.is_repository.execute(&dir).await? {
            return Ok(ListStashesUseCaseResponse { stashes: Vec::new() });
        }
        let stashes = self.deps.list_stashes.execute(&dir).await?;
        Ok(ListStashesUseCaseResponse { stashes })
    }
}

#[cfg(test)]
#[path = "list_stashes_use_case_tests.rs"]
mod tests;

use crate::request::{ListRemotesUseCaseRequest, ResolveGitDirServiceRequest};
use crate::response::ListRemotesUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ResolveGitDirService;
use cyrano_domain::ports::{IsRepository, ListRemotes};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ListRemotesUseCase`] needs.
pub struct ListRemotesUseCaseDeps {
    pub dir: Arc<ResolveGitDirService>,
    pub is_repository: Arc<dyn IsRepository>,
    pub list: Arc<dyn ListRemotes>,
}

/// The remotes of a repository; none outside of one.
pub struct ListRemotesUseCase {
    deps: ListRemotesUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ListRemotesUseCase {
    pub fn new(deps: ListRemotesUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: ListRemotesUseCaseRequest,
    ) -> Result<ListRemotesUseCaseResponse, DomainError> {
        let ListRemotesUseCaseRequest { target } = request;
        let dir = self
            .deps
            .dir
            .execute(ResolveGitDirServiceRequest { target })
            .await?
            .dir;
        let remotes = if self.deps.is_repository.execute(&dir).await? {
            self.deps.list.execute(&dir).await?
        } else {
            Vec::new()
        };
        Ok(ListRemotesUseCaseResponse { remotes })
    }
}

#[cfg(test)]
#[path = "list_remotes_use_case_tests.rs"]
mod tests;

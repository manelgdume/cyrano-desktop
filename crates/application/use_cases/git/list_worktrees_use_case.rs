use crate::request::{
    ListRepoWorktreesServiceRequest, ListWorktreesUseCaseRequest, ResolveGitDirServiceRequest,
};
use crate::response::ListWorktreesUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{ListRepoWorktreesService, ResolveGitDirService};
use cyrano_domain::ports::IsRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ListWorktreesUseCase`] needs.
pub struct ListWorktreesUseCaseDeps {
    pub dir: Arc<ResolveGitDirService>,
    pub is_repository: Arc<dyn IsRepository>,
    pub list: Arc<ListRepoWorktreesService>,
}

/// The worktrees of a repository; none outside of one.
pub struct ListWorktreesUseCase {
    deps: ListWorktreesUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ListWorktreesUseCase {
    pub fn new(deps: ListWorktreesUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: ListWorktreesUseCaseRequest,
    ) -> Result<ListWorktreesUseCaseResponse, DomainError> {
        let ListWorktreesUseCaseRequest { target } = request;
        let dir = self
            .deps
            .dir
            .execute(ResolveGitDirServiceRequest { target })
            .await?
            .dir;
        if !self.deps.is_repository.execute(&dir).await? {
            return Ok(ListWorktreesUseCaseResponse {
                worktrees: Vec::new(),
            });
        }
        let request = ListRepoWorktreesServiceRequest { dir: &dir };
        let worktrees = self.deps.list.execute(request).await?.worktrees;
        Ok(ListWorktreesUseCaseResponse { worktrees })
    }
}

#[cfg(test)]
#[path = "list_worktrees_use_case_tests.rs"]
mod tests;

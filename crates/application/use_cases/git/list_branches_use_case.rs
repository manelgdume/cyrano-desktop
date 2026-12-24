use crate::request::{GitTarget, ListBranchesUseCaseRequest, ResolveGitDirServiceRequest};
use crate::response::ListBranchesUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ResolveGitDirService;
use cyrano_domain::ports::{IsRepository, ListBranches};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ListBranchesUseCase`] needs.
pub struct ListBranchesUseCaseDeps {
    pub dir: Arc<ResolveGitDirService>,
    pub is_repository: Arc<dyn IsRepository>,
    pub list_branches: Arc<dyn ListBranches>,
}

/// The branches a new session's worktree can start from: the project's local branches, the
/// checked-out one first. Empty when the project is not a git repository.
pub struct ListBranchesUseCase {
    deps: ListBranchesUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ListBranchesUseCase {
    pub fn new(deps: ListBranchesUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        input: ListBranchesUseCaseRequest,
    ) -> Result<ListBranchesUseCaseResponse, DomainError> {
        let ListBranchesUseCaseRequest { project_id } = input;
        let dir = self
            .deps
            .dir
            .execute(ResolveGitDirServiceRequest {
                target: GitTarget {
                    project_id,
                    session_id: None,
                },
            })
            .await?;
        if !self.deps.is_repository.execute(&dir.dir).await? {
            return Ok(ListBranchesUseCaseResponse { branches: Vec::new() });
        }
        let branches = self.deps.list_branches.execute(&dir.dir).await?;
        Ok(ListBranchesUseCaseResponse { branches })
    }
}

#[cfg(test)]
#[path = "list_branches_use_case_tests.rs"]
mod tests;

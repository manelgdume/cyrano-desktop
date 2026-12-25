use crate::request::{ListBranchFilesUseCaseRequest, ResolveRepoDirServiceRequest};
use crate::response::ListBranchFilesUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ResolveRepoDirService;
use cyrano_domain::ports::{ListBranchFiles, ListBranchFilesInput};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ListBranchFilesUseCase`] needs.
pub struct ListBranchFilesUseCaseDeps {
    pub dir: Arc<ResolveRepoDirService>,
    pub list_branch_files: Arc<dyn ListBranchFiles>,
}

/// The Files tab on a branch other than the one checked out there.
pub struct ListBranchFilesUseCase {
    deps: ListBranchFilesUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ListBranchFilesUseCase {
    pub fn new(deps: ListBranchFilesUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: ListBranchFilesUseCaseRequest,
    ) -> Result<ListBranchFilesUseCaseResponse, DomainError> {
        let ListBranchFilesUseCaseRequest { target, branch } = request;
        let dir = self
            .deps
            .dir
            .execute(ResolveRepoDirServiceRequest { target })
            .await?
            .dir;
        let mut files = self
            .deps
            .list_branch_files
            .execute(ListBranchFilesInput {
                dir: &dir,
                branch: &branch,
            })
            .await?;
        files.sort();
        Ok(ListBranchFilesUseCaseResponse { files })
    }
}

#[cfg(test)]
#[path = "list_branch_files_use_case_tests.rs"]
mod tests;

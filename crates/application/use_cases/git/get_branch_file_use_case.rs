use crate::request::{GetBranchFileUseCaseRequest, ResolveRepoDirServiceRequest};
use crate::response::GetBranchFileUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ResolveRepoDirService;
use cyrano_domain::ports::{GetBranchFile, GetBranchFileInput};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`GetBranchFileUseCase`] needs.
pub struct GetBranchFileUseCaseDeps {
    pub dir: Arc<ResolveRepoDirService>,
    pub get_branch_file: Arc<dyn GetBranchFile>,
}

/// A file as a branch has it, to read it without switching to the branch.
pub struct GetBranchFileUseCase {
    deps: GetBranchFileUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl GetBranchFileUseCase {
    pub fn new(deps: GetBranchFileUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: GetBranchFileUseCaseRequest,
    ) -> Result<GetBranchFileUseCaseResponse, DomainError> {
        let GetBranchFileUseCaseRequest { target, branch, path } = request;
        let dir = self
            .deps
            .dir
            .execute(ResolveRepoDirServiceRequest { target })
            .await?
            .dir;
        let file = self
            .deps
            .get_branch_file
            .execute(GetBranchFileInput {
                dir: &dir,
                branch: &branch,
                path: &path,
            })
            .await?;
        Ok(GetBranchFileUseCaseResponse { file })
    }
}

#[cfg(test)]
#[path = "get_branch_file_use_case_tests.rs"]
mod tests;

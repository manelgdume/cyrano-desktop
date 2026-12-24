use crate::request::{ListFilesUseCaseRequest, ResolveGitDirServiceRequest};
use crate::response::ListFilesUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ResolveGitDirService;
use cyrano_domain::ports::{GlobFiles, GlobFilesInput};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ListFilesUseCase`] needs.
pub struct ListFilesUseCaseDeps {
    pub dir: Arc<ResolveGitDirService>,
    pub glob: Arc<dyn GlobFiles>,
}

/// Files tab with the "all" filter.
pub struct ListFilesUseCase {
    deps: ListFilesUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ListFilesUseCase {
    pub fn new(deps: ListFilesUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: ListFilesUseCaseRequest,
    ) -> Result<ListFilesUseCaseResponse, DomainError> {
        let ListFilesUseCaseRequest { target } = request;
        let dir = self
            .deps
            .dir
            .execute(ResolveGitDirServiceRequest { target })
            .await?;
        let mut files = self
            .deps
            .glob
            .execute(GlobFilesInput {
                root: &dir.dir,
                pattern: "**/*",
                limit: 5000,
            })
            .await?;
        files.sort();
        Ok(ListFilesUseCaseResponse { files })
    }
}

#[cfg(test)]
#[path = "list_files_use_case_tests.rs"]
mod tests;

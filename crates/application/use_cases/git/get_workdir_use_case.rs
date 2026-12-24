use crate::request::{GetWorkdirUseCaseRequest, ResolveGitDirServiceRequest};
use crate::response::GetWorkdirUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ResolveGitDirService;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`GetWorkdirUseCase`] needs.
pub struct GetWorkdirUseCaseDeps {
    pub dir: Arc<ResolveGitDirService>,
}

/// The folder git and the editor work in (worktree or project root), for "Open in editor".
pub struct GetWorkdirUseCase {
    deps: GetWorkdirUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl GetWorkdirUseCase {
    pub fn new(deps: GetWorkdirUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: GetWorkdirUseCaseRequest,
    ) -> Result<GetWorkdirUseCaseResponse, DomainError> {
        let GetWorkdirUseCaseRequest { target } = request;
        let dir = self
            .deps
            .dir
            .execute(ResolveGitDirServiceRequest { target })
            .await?
            .dir;
        Ok(GetWorkdirUseCaseResponse { dir })
    }
}

#[cfg(test)]
#[path = "get_workdir_use_case_tests.rs"]
mod tests;

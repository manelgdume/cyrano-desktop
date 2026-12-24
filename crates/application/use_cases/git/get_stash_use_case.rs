use crate::request::{GetStashUseCaseRequest, ResolveRepoDirServiceRequest};
use crate::response::GetStashUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::ResolveRepoDirService;
use cyrano_domain::exceptions::GitError;
use cyrano_domain::ports::{GetStashPatch, GetStashPatchInput};
use cyrano_domain::request::ParsePatchServiceRequest;
use cyrano_domain::services::ParsePatchService;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`GetStashUseCase`] needs.
pub struct GetStashUseCaseDeps {
    pub dir: Arc<ResolveRepoDirService>,
    pub get_patch: Arc<dyn GetStashPatch>,
}

/// What a stash holds, to look at before bringing it back.
pub struct GetStashUseCase {
    deps: GetStashUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl GetStashUseCase {
    pub fn new(deps: GetStashUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: GetStashUseCaseRequest,
    ) -> Result<GetStashUseCaseResponse, DomainError> {
        let GetStashUseCaseRequest { target, id } = request;
        if id.is_empty() || !id.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(GitError::InvalidValue {
                field: "stash",
                reason: "it is not the id of a stash".into(),
            }
            .into());
        }
        let dir = self
            .deps
            .dir
            .execute(ResolveRepoDirServiceRequest { target })
            .await?
            .dir;
        let input = GetStashPatchInput { dir: &dir, id: &id };
        let patch = &self.deps.get_patch.execute(input).await?;
        let files = ParsePatchService::new()
            .execute(ParsePatchServiceRequest { patch })
            .files;
        Ok(GetStashUseCaseResponse { files })
    }
}

#[cfg(test)]
#[path = "get_stash_use_case_tests.rs"]
mod tests;

use crate::request::CloneRepositoryUseCaseRequest;
use crate::response::CloneRepositoryUseCaseResponse;
use cyrano_domain::exceptions::GitError;
use cyrano_domain::ports::{CloneRepository, CloneRepositoryInput};
use cyrano_domain::value_objects::RepositoryUrl;
use cyrano_shared::errors::DomainError;
use std::path::Path;
use std::sync::Arc;

/// What [`CloneRepositoryUseCase`] needs.
pub struct CloneRepositoryUseCaseDeps {
    pub clone: Arc<dyn CloneRepository>,
}

/// Clones a repository into a new folder, named after it.
pub struct CloneRepositoryUseCase {
    deps: CloneRepositoryUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl CloneRepositoryUseCase {
    pub fn new(deps: CloneRepositoryUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: CloneRepositoryUseCaseRequest,
    ) -> Result<CloneRepositoryUseCaseResponse, DomainError> {
        let CloneRepositoryUseCaseRequest { url, parent } = request;
        let url = RepositoryUrl::parse(&url).ok_or(GitError::InvalidValue {
            field: "url",
            reason: "must be the address of a repository".into(),
        })?;
        let folder = url.folder_name();
        self.deps
            .clone
            .execute(CloneRepositoryInput {
                url: url.as_str(),
                parent: &parent,
                folder,
            })
            .await?;
        let path = Path::new(&parent).join(folder).to_string_lossy().into_owned();
        Ok(CloneRepositoryUseCaseResponse { path })
    }
}

#[cfg(test)]
#[path = "clone_repository_use_case_tests.rs"]
mod tests;

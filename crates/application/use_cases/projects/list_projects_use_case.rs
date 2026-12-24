use crate::response::ListProjectsUseCaseResponse;
use cyrano_domain::repositories::ProjectRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ListProjectsUseCase`] needs.
pub struct ListProjectsUseCaseDeps {
    pub projects: Arc<dyn ProjectRepository>,
}

pub struct ListProjectsUseCase {
    deps: ListProjectsUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ListProjectsUseCase {
    pub fn new(deps: ListProjectsUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self) -> Result<ListProjectsUseCaseResponse, DomainError> {
        self.deps
            .projects
            .list()
            .await
            .map_err(DomainError::from)
            .map(|projects| ListProjectsUseCaseResponse { projects })
    }
}

#[cfg(test)]
#[path = "list_projects_use_case_tests.rs"]
mod tests;

use crate::request::GetProjectServiceRequest;
use crate::response::GetProjectServiceResponse;
use cyrano_domain::exceptions::ProjectError;
use cyrano_domain::repositories::ProjectRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`GetProjectService`] needs.
pub struct GetProjectServiceDeps {
    pub projects: Arc<dyn ProjectRepository>,
}

/// A project, or `NotFound`.
pub struct GetProjectService {
    deps: GetProjectServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl GetProjectService {
    pub fn new(deps: GetProjectServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: GetProjectServiceRequest,
    ) -> Result<GetProjectServiceResponse, DomainError> {
        let GetProjectServiceRequest { id } = request;
        self.deps
            .projects
            .get(id)
            .await?
            .ok_or_else(|| DomainError::from(ProjectError::NotFound(id.to_string())))
            .map(|project| GetProjectServiceResponse { project })
    }
}

#[cfg(test)]
#[path = "get_project_service_tests.rs"]
mod tests;

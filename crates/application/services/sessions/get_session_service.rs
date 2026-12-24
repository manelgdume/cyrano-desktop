use crate::request::GetSessionServiceRequest;
use crate::response::GetSessionServiceResponse;
use cyrano_domain::exceptions::SessionError;
use cyrano_domain::repositories::SessionRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`GetSessionService`] needs.
pub struct GetSessionServiceDeps {
    pub sessions: Arc<dyn SessionRepository>,
}

/// A session, or `NotFound`.
pub struct GetSessionService {
    deps: GetSessionServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl GetSessionService {
    pub fn new(deps: GetSessionServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: GetSessionServiceRequest,
    ) -> Result<GetSessionServiceResponse, DomainError> {
        let GetSessionServiceRequest { id } = request;
        self.deps
            .sessions
            .get(id)
            .await?
            .ok_or_else(|| DomainError::from(SessionError::NotFound(id.to_string())))
            .map(|session| GetSessionServiceResponse { session })
    }
}

#[cfg(test)]
#[path = "get_session_service_tests.rs"]
mod tests;

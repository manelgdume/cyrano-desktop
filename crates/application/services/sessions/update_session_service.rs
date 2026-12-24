use crate::request::UpdateSessionServiceRequest;
use crate::response::UpdateSessionServiceResponse;
use cyrano_domain::exceptions::SessionError;
use cyrano_domain::ports::{CurrentTime, EmitEvent};
use cyrano_domain::repositories::SessionRepository;
use cyrano_domain::value_objects::DomainEvent;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`UpdateSessionService`] needs.
pub struct UpdateSessionServiceDeps {
    pub sessions: Arc<dyn SessionRepository>,
    pub events: Arc<dyn EmitEvent>,
    pub clock: Arc<dyn CurrentTime>,
}

/// Changes something of a session and shows it: the only way a stored one changes.
pub struct UpdateSessionService {
    deps: UpdateSessionServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl UpdateSessionService {
    pub fn new(deps: UpdateSessionServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: UpdateSessionServiceRequest,
    ) -> Result<UpdateSessionServiceResponse, DomainError> {
        let UpdateSessionServiceRequest { session_id, changes } = request;
        let session = self
            .deps
            .sessions
            .update(session_id, changes, self.deps.clock.execute())
            .await?
            .ok_or_else(|| SessionError::NotFound(session_id.to_string()))?;
        self.deps
            .events
            .execute(DomainEvent::SessionUpdated(session.clone()));
        Ok(UpdateSessionServiceResponse { session })
    }
}

#[cfg(test)]
#[path = "update_session_service_tests.rs"]
mod tests;

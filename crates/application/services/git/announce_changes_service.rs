use crate::request::AnnounceChangesServiceRequest;
use cyrano_domain::ports::EmitEvent;
use cyrano_domain::value_objects::DomainEvent;
use std::sync::Arc;

/// What [`AnnounceChangesService`] needs.
pub struct AnnounceChangesServiceDeps {
    pub events: Arc<dyn EmitEvent>,
}

/// Tells the right panel that a target's files or git state changed.
pub struct AnnounceChangesService {
    deps: AnnounceChangesServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl AnnounceChangesService {
    pub fn new(deps: AnnounceChangesServiceDeps) -> Self {
        Self { deps }
    }

    pub fn execute(&self, request: AnnounceChangesServiceRequest) {
        let AnnounceChangesServiceRequest { target } = request;
        self.deps.events.execute(DomainEvent::ChangesUpdated {
            project_id: target.project_id,
            session_id: target.session_id,
        });
    }
}

#[cfg(test)]
#[path = "announce_changes_service_tests.rs"]
mod tests;

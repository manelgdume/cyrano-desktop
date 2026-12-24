use crate::request::SaveAgentRunServiceRequest;
use cyrano_domain::ports::EmitEvent;
use cyrano_domain::repositories::AgentRunRepository;
use cyrano_domain::value_objects::DomainEvent;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`SaveAgentRunService`] needs.
pub struct SaveAgentRunServiceDeps {
    pub runs: Arc<dyn AgentRunRepository>,
    pub events: Arc<dyn EmitEvent>,
}

/// Saves how a run is doing and shows it.
pub struct SaveAgentRunService {
    deps: SaveAgentRunServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl SaveAgentRunService {
    pub fn new(deps: SaveAgentRunServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(&self, request: SaveAgentRunServiceRequest<'a>) -> Result<(), DomainError> {
        let SaveAgentRunServiceRequest { run } = request;
        self.deps.runs.update(run).await?;
        self.deps
            .events
            .execute(DomainEvent::AgentRunUpdated(run.clone()));
        Ok(())
    }
}

#[cfg(test)]
#[path = "save_agent_run_service_tests.rs"]
mod tests;

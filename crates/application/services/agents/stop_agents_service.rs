use crate::request::StopAgentsServiceRequest;
use crate::response::StopAgentsServiceResponse;
use cyrano_domain::ports::StopAgentRuns;
use cyrano_domain::repositories::AgentRunRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`StopAgentsService`] needs.
pub struct StopAgentsServiceDeps {
    pub runs: Arc<dyn AgentRunRepository>,
    pub stop: Arc<dyn StopAgentRuns>,
}

/// Stops the agents of some sessions and waits until they have: afterwards nothing touches the
/// sessions nor their files.
pub struct StopAgentsService {
    deps: StopAgentsServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl StopAgentsService {
    pub fn new(deps: StopAgentsServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: StopAgentsServiceRequest,
    ) -> Result<StopAgentsServiceResponse, DomainError> {
        let StopAgentsServiceRequest { session_ids } = request;
        let run_ids: Vec<_> = self
            .deps
            .runs
            .list_active()
            .await?
            .into_iter()
            .filter(|run| session_ids.contains(&run.session_id))
            .map(|run| run.id)
            .collect();
        Ok(StopAgentsServiceResponse {
            stopped: self.deps.stop.execute(run_ids).await,
        })
    }
}

#[cfg(test)]
#[path = "stop_agents_service_tests.rs"]
mod tests;

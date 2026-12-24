use crate::request::{StopAgentsServiceRequest, StopSessionUseCaseRequest};
use crate::response::StopSessionUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::StopAgentsService;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`StopSessionUseCase`] needs.
pub struct StopSessionUseCaseDeps {
    pub stop_agents: Arc<StopAgentsService>,
}

/// "Stop" on one session; it is over once the agent has stopped. `false` when it was not
/// running or queued.
pub struct StopSessionUseCase {
    deps: StopSessionUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl StopSessionUseCase {
    pub fn new(deps: StopSessionUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: StopSessionUseCaseRequest,
    ) -> Result<StopSessionUseCaseResponse, DomainError> {
        let StopSessionUseCaseRequest { session_id } = request;
        let response = self
            .deps
            .stop_agents
            .execute(StopAgentsServiceRequest {
                session_ids: vec![session_id],
            })
            .await?;
        Ok(StopSessionUseCaseResponse {
            stopped: response.stopped > 0,
        })
    }
}

#[cfg(test)]
#[path = "stop_session_use_case_tests.rs"]
mod tests;

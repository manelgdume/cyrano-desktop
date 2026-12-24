use crate::response::StopAllSessionsUseCaseResponse;
use cyrano_domain::ports::StopAgentRuns;
use cyrano_domain::repositories::AgentRunRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`StopAllSessionsUseCase`] needs.
pub struct StopAllSessionsUseCaseDeps {
    pub runs: Arc<dyn AgentRunRepository>,
    pub stop: Arc<dyn StopAgentRuns>,
}

/// "Stop all". Returns how many agents were stopped.
pub struct StopAllSessionsUseCase {
    deps: StopAllSessionsUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl StopAllSessionsUseCase {
    pub fn new(deps: StopAllSessionsUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self) -> Result<StopAllSessionsUseCaseResponse, DomainError> {
        let runs = self.deps.runs.list_active().await?;
        let run_ids = runs.iter().map(|run| run.id).collect();
        Ok(StopAllSessionsUseCaseResponse {
            stopped: self.deps.stop.execute(run_ids).await,
        })
    }
}

#[cfg(test)]
#[path = "stop_all_sessions_use_case_tests.rs"]
mod tests;

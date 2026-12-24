use crate::request::EndAgentRunServiceRequest;
use crate::response::RecoverAgentRunsUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::EndAgentRunService;
use cyrano_domain::repositories::AgentRunRepository;
use cyrano_domain::value_objects::AgentRunEnd;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`RecoverAgentRunsUseCase`] needs.
pub struct RecoverAgentRunsUseCaseDeps {
    pub runs: Arc<dyn AgentRunRepository>,
    pub end_run: Arc<EndAgentRunService>,
}

/// At startup: runs from a previous launch cannot go on, so those that had not ended are
/// interrupted.
pub struct RecoverAgentRunsUseCase {
    deps: RecoverAgentRunsUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl RecoverAgentRunsUseCase {
    pub fn new(deps: RecoverAgentRunsUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self) -> Result<RecoverAgentRunsUseCaseResponse, DomainError> {
        let left_going = self.deps.runs.list_active().await?;
        for run in &left_going {
            self.deps
                .end_run
                .execute(EndAgentRunServiceRequest {
                    run_id: run.id,
                    end: AgentRunEnd::Interrupted,
                })
                .await?;
        }
        Ok(RecoverAgentRunsUseCaseResponse {
            recovered: left_going.len(),
        })
    }
}

#[cfg(test)]
#[path = "recover_agent_runs_use_case_tests.rs"]
mod tests;

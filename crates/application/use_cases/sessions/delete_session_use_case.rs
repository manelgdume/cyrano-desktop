use crate::request::{
    DeleteSessionUseCaseRequest, GetSessionServiceRequest, PurgeSessionServiceRequest,
    StopAgentsServiceRequest,
};
#[cfg_attr(test, mockall_double::double)]
use crate::services::{GetSessionService, PurgeSessionService, StopAgentsService};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`DeleteSessionUseCase`] needs.
pub struct DeleteSessionUseCaseDeps {
    pub stop_agents: Arc<StopAgentsService>,
    pub get_session: Arc<GetSessionService>,
    pub purge: Arc<PurgeSessionService>,
}

/// Deletes a session for good, with its history. Its worktree goes too, uncommitted work
/// included (its branch and commits stay), and so do the terminals opened in it. If its agent
/// is working, it is stopped first.
pub struct DeleteSessionUseCase {
    deps: DeleteSessionUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl DeleteSessionUseCase {
    pub fn new(deps: DeleteSessionUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self, request: DeleteSessionUseCaseRequest) -> Result<(), DomainError> {
        let DeleteSessionUseCaseRequest { id } = request;
        self.deps
            .stop_agents
            .execute(StopAgentsServiceRequest {
                session_ids: vec![id],
            })
            .await?;
        // Read once it has stopped: until then the agent can change it.
        let session = self
            .deps
            .get_session
            .execute(GetSessionServiceRequest { id })
            .await?
            .session;
        self.deps
            .purge
            .execute(PurgeSessionServiceRequest { session: &session })
            .await
    }
}

#[cfg(test)]
#[path = "delete_session_use_case_tests.rs"]
mod tests;

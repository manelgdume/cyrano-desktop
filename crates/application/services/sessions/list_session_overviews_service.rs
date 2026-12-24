use crate::response::ListSessionOverviewsServiceResponse;
use cyrano_domain::entities::{AgentRun, SessionId, SessionOverview};
use cyrano_domain::repositories::{AgentRunRepository, SessionRepository};
use cyrano_shared::errors::DomainError;
use std::collections::HashMap;
use std::sync::Arc;

/// What [`ListSessionOverviewsService`] needs.
pub struct ListSessionOverviewsServiceDeps {
    pub sessions: Arc<dyn SessionRepository>,
    pub runs: Arc<dyn AgentRunRepository>,
}

/// The sessions that are not archived, oldest first, each with its last run.
pub struct ListSessionOverviewsService {
    deps: ListSessionOverviewsServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl ListSessionOverviewsService {
    pub fn new(deps: ListSessionOverviewsServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self) -> Result<ListSessionOverviewsServiceResponse, DomainError> {
        let sessions = self.deps.sessions.list_active().await?;
        let mut last_runs: HashMap<SessionId, AgentRun> = self
            .deps
            .runs
            .list_last()
            .await?
            .into_iter()
            .map(|run| (run.session_id, run))
            .collect();
        Ok(ListSessionOverviewsServiceResponse {
            sessions: sessions
                .into_iter()
                .map(|session| SessionOverview {
                    last_run: last_runs.remove(&session.id),
                    session,
                })
                .collect(),
        })
    }
}

#[cfg(test)]
#[path = "list_session_overviews_service_tests.rs"]
mod tests;

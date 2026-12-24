use crate::response::{AgentRunResponse, SessionResponse};
use cyrano_domain::entities::SessionOverview;
use serde::Serialize;

/// A session and its last run, which says what the session is doing.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SessionOverviewResponse {
    pub session: SessionResponse,
    /// `None` until it gets a prompt.
    pub last_run: Option<AgentRunResponse>,
}

impl From<SessionOverview> for SessionOverviewResponse {
    fn from(overview: SessionOverview) -> Self {
        Self {
            session: overview.session.into(),
            last_run: overview.last_run.map(Into::into),
        }
    }
}

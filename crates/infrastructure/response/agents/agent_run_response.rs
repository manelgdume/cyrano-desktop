use crate::response::{n32, rfc3339, AgentRunEndResponse, SessionStatusResponse};
use cyrano_domain::entities::AgentRun;
use cyrano_domain::value_objects::AgentRunState;
use serde::Serialize;

/// What an agent did, or is doing, with one prompt.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct AgentRunResponse {
    pub id: String,
    pub session_id: String,
    pub prompt_id: String,
    /// What its session shows while this is its last run.
    pub status: SessionStatusResponse,
    /// `None` while it is going.
    pub end: Option<AgentRunEndResponse>,
    pub context_tokens: u32,
    pub updated_at: String,
}

impl From<AgentRun> for AgentRunResponse {
    fn from(run: AgentRun) -> Self {
        Self {
            id: run.id.to_string(),
            session_id: run.session_id.to_string(),
            prompt_id: run.prompt_id.to_string(),
            status: run.status().into(),
            context_tokens: n32(run.context_tokens),
            updated_at: rfc3339(run.updated_at),
            end: match run.state {
                AgentRunState::Ended(end) => Some(end.into()),
                AgentRunState::Queued | AgentRunState::Running | AgentRunState::NeedsPermission => None,
            },
        }
    }
}

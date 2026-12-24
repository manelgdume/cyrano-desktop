use crate::response::UsageTotalResponse;
use cyrano_domain::entities::{SessionUsage, UsedSession};

/// What a session has used, its subagents included.
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SessionUsageResponse {
    /// `null` for all the deleted ones together.
    pub session: Option<UsedSessionResponse>,
    pub total: UsageTotalResponse,
}

#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UsedSessionResponse {
    pub id: String,
    pub title: String,
    /// The name of its project.
    pub project: String,
}

impl From<SessionUsage> for SessionUsageResponse {
    fn from(usage: SessionUsage) -> Self {
        Self {
            session: usage.session.map(Into::into),
            total: usage.total.into(),
        }
    }
}

impl From<UsedSession> for UsedSessionResponse {
    fn from(session: UsedSession) -> Self {
        Self {
            id: session.id.to_string(),
            title: session.title,
            project: session.project,
        }
    }
}

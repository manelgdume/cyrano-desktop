use crate::response::{n32, rfc3339, AgentModeResponse, EffortResponse};
use cyrano_domain::entities::Session;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SessionResponse {
    pub id: String,
    pub project_id: String,
    pub title: String,
    pub branch: Option<String>,
    /// Branch the worktree starts from; `None`: the project's checked-out branch.
    pub base_branch: Option<String>,
    pub worktree_path: Option<String>,
    pub agent_mode: AgentModeResponse,
    /// `provider/model`, or `None` for the default model.
    pub model: Option<String>,
    /// Reasoning level, or `None` for the default from settings.
    pub effort: Option<EffortResponse>,
    pub fast: bool,
    pub compact_at: Option<u32>,
    pub archived: bool,
    pub created_at: String,
    pub updated_at: String,
}

impl From<Session> for SessionResponse {
    fn from(session: Session) -> Self {
        Self {
            id: session.id.to_string(),
            project_id: session.project_id.to_string(),
            title: session.title,
            branch: session.branch,
            base_branch: session.base_branch,
            worktree_path: session.worktree_path,
            agent_mode: session.agent_mode.into(),
            model: session.model.map(|m| m.key()),
            effort: session.effort.map(Into::into),
            fast: session.fast,
            compact_at: session.compact_at.map(n32),
            archived: session.archived,
            created_at: rfc3339(session.created_at),
            updated_at: rfc3339(session.updated_at),
        }
    }
}

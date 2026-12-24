use crate::request::{AgentModeRequest, ChangeRequest, EffortRequest};

/// Input of [`update_session_command`](crate::commands::sessions::update_session_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSessionCommandRequest {
    pub session_id: String,
    pub title: Option<String>,
    /// `provider/model`; reset, or a blank key, goes back to the default model.
    #[specta(optional)]
    pub model: Option<ChangeRequest<String>>,
    /// Ask, agent or plan, from the next turn.
    pub agent_mode: Option<AgentModeRequest>,
    /// Reset goes back to the settings default.
    #[specta(optional)]
    pub effort: Option<ChangeRequest<EffortRequest>>,
    pub fast: Option<bool>,
    /// The threshold in input tokens; reset, or no tokens, turns compaction off.
    #[specta(optional)]
    pub compact_at: Option<ChangeRequest<u32>>,
    /// Branch the worktree starts from, until it exists; reset, or a blank name, goes back to
    /// the checked-out one.
    #[specta(optional)]
    pub base_branch: Option<ChangeRequest<String>>,
}

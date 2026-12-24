use crate::value_objects::{AgentMode, Change, Effort, ModelRef};

/// What changes in a session; the rest stays as it is stored. Whoever changes a session says only
/// this, so two changes made at the same time do not undo each other.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionChanges {
    pub title: Option<String>,
    pub branch: Option<String>,
    /// Branch the worktree starts from; reset goes back to the checked-out one.
    pub base_branch: Change<String>,
    /// Reset leaves the session without a worktree.
    pub worktree_path: Change<String>,
    /// Ask, agent or plan; applies from the next turn.
    pub agent_mode: Option<AgentMode>,
    /// Reset goes back to the default model.
    pub model: Change<ModelRef>,
    /// Reset goes back to the default reasoning level.
    pub effort: Change<Effort>,
    pub fast: Option<bool>,
    /// Reset turns compaction off.
    pub compact_at: Change<u64>,
    pub archived: Option<bool>,
}

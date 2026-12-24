use crate::value_objects::StashScope;

/// What to do with the stashes of a repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StashAction {
    /// Set changes aside; without a message git describes them.
    Save {
        message: Option<String>,
        scope: StashScope,
    },
    /// Bring a stash's changes back and keep it.
    Apply { id: String },
    /// Bring a stash's changes back and forget it.
    Pop { id: String },
    /// Forget a stash without bringing it back.
    Drop { id: String },
    /// Forget every stash.
    Clear,
}

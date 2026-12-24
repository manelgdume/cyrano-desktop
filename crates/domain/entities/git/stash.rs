use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

/// Changes set aside with `git stash`. A repository's worktrees share them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stash {
    /// Its commit, which stays the same while other stashes come and go.
    pub id: String,
    /// What it was saved with (`On main: half-done login`).
    pub message: String,
    pub time: OffsetDateTime,
}

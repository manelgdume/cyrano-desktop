use serde::{Deserialize, Serialize};

/// Text of a file at HEAD, in the index and on disk (`None` where it does not exist).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FileVersions {
    pub head: Option<String>,
    pub index: Option<String>,
    pub worktree: Option<String>,
    /// The file is binary; versions are not loaded.
    pub binary: bool,
}

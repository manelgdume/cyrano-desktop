use crate::value_objects::ChangeKind;
use serde::{Deserialize, Serialize};

/// One changed path. A file with both staged and unstaged edits appears twice.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileChange {
    pub path: String,
    pub kind: ChangeKind,
    pub staged: bool,
    pub added: u32,
    pub removed: u32,
}

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrepMatch {
    /// Path relative to the searched root, with `/` separators.
    pub path: String,
    pub line: u64,
    pub text: String,
}

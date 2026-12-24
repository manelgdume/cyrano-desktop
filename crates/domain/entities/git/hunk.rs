use crate::entities::DiffLine;
use serde::{Deserialize, Serialize};

/// A run of changed lines with their context (`@@ -1,3 +1,4 @@`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hunk {
    pub header: String,
    pub lines: Vec<DiffLine>,
}

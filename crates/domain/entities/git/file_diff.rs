use crate::entities::Hunk;
use serde::{Deserialize, Serialize};

/// Line diff of one file.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct FileDiff {
    pub added: u32,
    pub removed: u32,
    pub hunks: Vec<Hunk>,
}

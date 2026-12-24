use crate::value_objects::LineKind;
use serde::{Deserialize, Serialize};

/// One line of a diff, with its number in the old and the new text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffLine {
    pub kind: LineKind,
    pub old_line: Option<u32>,
    pub new_line: Option<u32>,
    pub text: String,
}

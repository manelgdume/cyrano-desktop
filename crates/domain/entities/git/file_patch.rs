use crate::entities::FileDiff;
use crate::value_objects::ChangeKind;

/// What a commit or a stash does to one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilePatch {
    pub path: String,
    pub kind: ChangeKind,
    /// Its contents are not text, so `diff` is empty.
    pub binary: bool,
    pub diff: FileDiff,
}

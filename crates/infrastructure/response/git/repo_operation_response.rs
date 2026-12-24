use cyrano_domain::value_objects::RepoOperation;
use serde::Serialize;

/// What git stopped half way, usually at a conflict.
#[derive(Debug, Clone, Copy, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum RepoOperationResponse {
    Merge,
    Rebase,
    CherryPick,
    Revert,
}

impl From<RepoOperation> for RepoOperationResponse {
    fn from(operation: RepoOperation) -> Self {
        match operation {
            RepoOperation::Merge => Self::Merge,
            RepoOperation::Rebase => Self::Rebase,
            RepoOperation::CherryPick => Self::CherryPick,
            RepoOperation::Revert => Self::Revert,
        }
    }
}

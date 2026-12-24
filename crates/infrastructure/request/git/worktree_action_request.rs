use cyrano_domain::value_objects::WorktreeAction;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WorktreeActionRequest {
    /// Check `branch` out in a new folder, creating it if it does not exist.
    Create { path: String, branch: String },
    /// Without `force` it is kept if it has uncommitted changes.
    Delete { path: String, force: bool },
}

impl From<WorktreeActionRequest> for WorktreeAction {
    fn from(action: WorktreeActionRequest) -> Self {
        match action {
            WorktreeActionRequest::Create { path, branch } => Self::Create { path, branch },
            WorktreeActionRequest::Delete { path, force } => Self::Delete { path, force },
        }
    }
}

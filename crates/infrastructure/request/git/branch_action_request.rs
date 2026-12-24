use cyrano_domain::value_objects::BranchAction;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum BranchActionRequest {
    /// Bring another branch's commits into the current one.
    Merge { branch: String },
    /// Move the current branch's commits on top of another one.
    Rebase { onto: String },
    /// Rename the current branch.
    Rename { name: String },
    /// Without `force` it is kept if its commits are nowhere else.
    Delete { branch: String, force: bool },
    /// Delete a branch (`origin/x`) from its remote.
    DeleteRemote { branch: String },
}

impl From<BranchActionRequest> for BranchAction {
    fn from(action: BranchActionRequest) -> Self {
        match action {
            BranchActionRequest::Merge { branch } => Self::Merge { branch },
            BranchActionRequest::Rebase { onto } => Self::Rebase { onto },
            BranchActionRequest::Rename { name } => Self::Rename { name },
            BranchActionRequest::Delete { branch, force } => Self::Delete { branch, force },
            BranchActionRequest::DeleteRemote { branch } => Self::DeleteRemote { branch },
        }
    }
}

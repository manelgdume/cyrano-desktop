use cyrano_domain::entities::Branch;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct BranchResponse {
    pub name: String,
    /// Checked out in the project folder.
    pub current: bool,
    /// A remote-tracking branch (`origin/main`), as of the last fetch.
    pub remote: bool,
}

impl From<Branch> for BranchResponse {
    fn from(branch: Branch) -> Self {
        Self {
            name: branch.name,
            current: branch.current,
            remote: branch.remote,
        }
    }
}

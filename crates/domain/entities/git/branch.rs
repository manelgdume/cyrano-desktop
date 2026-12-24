use serde::{Deserialize, Serialize};

/// A branch of a repository: a local one (`main`) or a remote-tracking one (`origin/main`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Branch {
    pub name: String,
    /// Checked out in the repository's own folder.
    pub current: bool,
    /// A remote-tracking branch, as of the last fetch.
    pub remote: bool,
}

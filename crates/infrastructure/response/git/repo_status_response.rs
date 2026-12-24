use crate::response::{FileChangeResponse, RepoOperationResponse};
use cyrano_domain::entities::RepoStatus;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RepoStatusResponse {
    pub branch: Option<String>,
    pub upstream: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub changes: Vec<FileChangeResponse>,
    /// A merge, rebase… waiting to be finished or aborted.
    pub operation: Option<RepoOperationResponse>,
}

impl From<RepoStatus> for RepoStatusResponse {
    fn from(status: RepoStatus) -> Self {
        Self {
            branch: status.branch,
            upstream: status.upstream,
            ahead: status.ahead,
            behind: status.behind,
            operation: status.operation.map(Into::into),
            changes: status
                .changes
                .into_iter()
                .map(|change| FileChangeResponse {
                    kind: change.kind.letter().into(),
                    path: change.path,
                    staged: change.staged,
                    added: change.added,
                    removed: change.removed,
                })
                .collect(),
        }
    }
}

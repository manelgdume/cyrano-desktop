use crate::entities::FileChange;
use crate::value_objects::RepoOperation;
use serde::{Deserialize, Serialize};

/// Branch, upstream and changed files of a repository or worktree.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RepoStatus {
    pub branch: Option<String>,
    pub upstream: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub changes: Vec<FileChange>,
    /// A merge, rebase… waiting to be finished or aborted.
    #[serde(default)]
    pub operation: Option<RepoOperation>,
}

impl RepoStatus {
    /// Something is in the index, ready to commit.
    pub fn has_staged(&self) -> bool {
        self.changes.iter().any(|change| change.staged)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::value_objects::ChangeKind;

    #[test]
    fn has_staged_when_one_change_is_in_the_index() {
        let status = |staged: &[bool]| RepoStatus {
            changes: staged
                .iter()
                .map(|staged| FileChange {
                    path: "a".into(),
                    kind: ChangeKind::Modified,
                    staged: *staged,
                    added: 0,
                    removed: 0,
                })
                .collect(),
            ..RepoStatus::default()
        };

        assert!(!status(&[]).has_staged());
        assert!(!status(&[false]).has_staged());
        assert!(status(&[false, true]).has_staged());
    }
}

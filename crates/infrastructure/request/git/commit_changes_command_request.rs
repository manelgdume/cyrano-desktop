/// Input of [`commit_changes_command`](crate::commands::git::commit_changes_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CommitChangesCommandRequest {
    pub project_id: String,
    /// `None`: the project root, else that session's worktree.
    pub session_id: Option<String>,
    /// May be blank when amending, to keep the last commit's.
    pub message: String,
    /// Stage every change first, even when some are staged already.
    pub all: bool,
    /// Add to the last commit instead of making a new one.
    pub amend: bool,
    /// Add a `Signed-off-by` line to a new commit.
    #[serde(default)]
    pub signoff: bool,
    pub push: bool,
}

/// Input of [`switch_branch_command`](crate::commands::git::switch_branch_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SwitchBranchCommandRequest {
    pub project_id: String,
    /// A local branch, or a remote-tracking one (`origin/x`) to work on as `x`.
    pub branch: String,
    /// Create it from the current commit, or from `start`.
    pub create: bool,
    /// Branch or tag a new branch starts from.
    #[serde(default)]
    pub start: Option<String>,
}

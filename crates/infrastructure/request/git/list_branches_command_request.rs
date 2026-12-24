/// Input of [`list_branches_command`](crate::commands::git::list_branches_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListBranchesCommandRequest {
    pub project_id: String,
}

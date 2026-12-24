/// Input of [`delete_project_command`](crate::commands::projects::delete_project_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct DeleteProjectCommandRequest {
    pub project_id: String,
}

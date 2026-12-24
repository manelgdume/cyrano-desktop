/// Input of [`create_project_command`](crate::commands::projects::create_project_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectCommandRequest {
    /// Comes from the native folder picker.
    pub path: String,
}

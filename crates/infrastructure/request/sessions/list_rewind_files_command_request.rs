/// Input of [`list_rewind_files_command`](crate::commands::sessions::list_rewind_files_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListRewindFilesCommandRequest {
    pub session_id: String,
    /// The prompt to go back to.
    pub message_id: String,
}

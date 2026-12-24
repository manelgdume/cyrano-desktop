use cyrano_application::response::ListRewindFilesUseCaseResponse;

/// Output of [`list_rewind_files_command`](crate::commands::sessions::list_rewind_files_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListRewindFilesCommandResponse {
    /// The files that go back to how they were.
    pub restored: Vec<String>,
    /// Those of `restored` that someone else changed too, while the agent was not working.
    pub edited_by_others: Vec<String>,
}

impl From<ListRewindFilesUseCaseResponse> for ListRewindFilesCommandResponse {
    fn from(response: ListRewindFilesUseCaseResponse) -> Self {
        Self {
            restored: response.restored,
            edited_by_others: response.edited_by_others,
        }
    }
}

use cyrano_domain::value_objects::CheckpointName;

/// What [`ListRewindFilesService`](crate::services::ListRewindFilesService) gives back.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListRewindFilesServiceResponse {
    /// Where the files go back to; `None` when nothing was saved to go back to.
    pub checkpoint: Option<CheckpointName>,
    /// The files that go back: what the agent changed and is not as it was.
    pub restored: Vec<String>,
    /// Those of `restored` that someone else changed too, while the agent was not working.
    pub edited_by_others: Vec<String>,
}

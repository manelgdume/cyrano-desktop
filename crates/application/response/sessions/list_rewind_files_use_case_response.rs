/// What [`ListRewindFilesUseCase`](crate::use_cases::sessions::ListRewindFilesUseCase) gives back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListRewindFilesUseCaseResponse {
    /// The files that go back to how they were.
    pub restored: Vec<String>,
    /// Those of `restored` that someone else changed too, while the agent was not working.
    pub edited_by_others: Vec<String>,
}

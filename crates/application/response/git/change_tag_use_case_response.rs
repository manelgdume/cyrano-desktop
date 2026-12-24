use cyrano_domain::entities::Tag;

/// What [`ChangeTagUseCase`](crate::use_cases::git::ChangeTagUseCase) gives back.
pub struct ChangeTagUseCaseResponse {
    /// The local tags left, newest first.
    pub tags: Vec<Tag>,
}

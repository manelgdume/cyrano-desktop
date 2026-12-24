use cyrano_domain::entities::Tag;

/// What [`ListTagsUseCase`](crate::use_cases::git::ListTagsUseCase) gives back.
pub struct ListTagsUseCaseResponse {
    /// Newest first. A remote only tells their names.
    pub tags: Vec<Tag>,
}

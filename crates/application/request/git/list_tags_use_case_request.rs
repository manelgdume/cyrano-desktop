use crate::request::GitTarget;

/// What [`ListTagsUseCase`](crate::use_cases::git::ListTagsUseCase) takes.
#[derive(Debug, Clone)]
pub struct ListTagsUseCaseRequest {
    pub target: GitTarget,
    /// Ask this remote for its tags, instead of listing the local ones.
    pub remote: Option<String>,
}

use crate::response::TagResponse;
use cyrano_application::response::ListTagsUseCaseResponse;

/// Output of [`list_tags_command`](crate::commands::git::list_tags_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListTagsCommandResponse {
    /// Newest first.
    pub tags: Vec<TagResponse>,
}

impl From<ListTagsUseCaseResponse> for ListTagsCommandResponse {
    fn from(response: ListTagsUseCaseResponse) -> Self {
        Self {
            tags: response.tags.into_iter().map(Into::into).collect(),
        }
    }
}

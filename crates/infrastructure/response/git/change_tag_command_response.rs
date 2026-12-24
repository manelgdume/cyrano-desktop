use crate::response::TagResponse;
use cyrano_application::response::ChangeTagUseCaseResponse;

/// Output of [`change_tag_command`](crate::commands::git::change_tag_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ChangeTagCommandResponse {
    /// Newest first.
    pub tags: Vec<TagResponse>,
}

impl From<ChangeTagUseCaseResponse> for ChangeTagCommandResponse {
    fn from(response: ChangeTagUseCaseResponse) -> Self {
        Self {
            tags: response.tags.into_iter().map(Into::into).collect(),
        }
    }
}

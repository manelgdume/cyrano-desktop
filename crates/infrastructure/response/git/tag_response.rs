use cyrano_domain::entities::Tag;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct TagResponse {
    pub name: String,
    /// The first line of its message or its commit's; empty for a remote's tag.
    pub summary: String,
}

impl From<Tag> for TagResponse {
    fn from(tag: Tag) -> Self {
        Self {
            name: tag.name,
            summary: tag.summary,
        }
    }
}

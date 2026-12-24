use crate::response::rfc3339;
use cyrano_domain::entities::Commit;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CommitResponse {
    pub id: String,
    pub short_id: String,
    pub summary: String,
    pub author: String,
    pub time: String,
    pub parents: Vec<String>,
    pub refs: Vec<String>,
}

impl From<Commit> for CommitResponse {
    fn from(commit: Commit) -> Self {
        Self {
            short_id: commit.short_id().to_string(),
            id: commit.id,
            summary: commit.summary,
            author: commit.author,
            time: rfc3339(commit.time),
            parents: commit.parents,
            refs: commit.refs,
        }
    }
}

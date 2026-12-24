use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Commit {
    pub id: String,
    pub summary: String,
    pub author: String,
    pub time: OffsetDateTime,
    pub parents: Vec<String>,
    /// Branch and tag names pointing at this commit (`HEAD -> main`, `origin/main`).
    pub refs: Vec<String>,
}

impl Commit {
    pub fn short_id(&self) -> &str {
        &self.id[..self.id.len().min(7)]
    }
}

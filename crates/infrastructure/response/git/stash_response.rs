use crate::response::rfc3339;
use cyrano_domain::entities::Stash;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct StashResponse {
    pub id: String,
    /// What it was saved with (`On main: half-done login`).
    pub message: String,
    pub time: String,
}

impl From<Stash> for StashResponse {
    fn from(stash: Stash) -> Self {
        Self {
            id: stash.id,
            message: stash.message,
            time: rfc3339(stash.time),
        }
    }
}

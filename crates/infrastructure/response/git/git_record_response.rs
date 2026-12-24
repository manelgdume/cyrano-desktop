use crate::response::{n32, rfc3339};
use cyrano_domain::entities::GitRecord;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GitRecordResponse {
    pub time: String,
    /// The folder it ran in.
    pub dir: String,
    pub command: String,
    pub ok: bool,
    pub duration_ms: u32,
    /// What git said; empty when nothing.
    pub output: String,
}

impl From<GitRecord> for GitRecordResponse {
    fn from(record: GitRecord) -> Self {
        Self {
            time: rfc3339(record.time),
            dir: record.dir,
            command: record.command,
            ok: record.ok,
            duration_ms: n32(record.duration_ms),
            output: record.output,
        }
    }
}

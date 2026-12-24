use crate::response::DiffLineResponse;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct HunkResponse {
    pub header: String,
    pub lines: Vec<DiffLineResponse>,
}

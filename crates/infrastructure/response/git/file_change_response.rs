use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FileChangeResponse {
    pub path: String,
    /// A, M, D, R, U (untracked), ! (conflict)
    pub kind: String,
    pub staged: bool,
    pub added: u32,
    pub removed: u32,
}

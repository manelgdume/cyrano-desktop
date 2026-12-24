use crate::response::FileDiffResponse;
use cyrano_domain::entities::FilePatch;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FilePatchResponse {
    pub path: String,
    /// A, M or D.
    pub kind: String,
    pub binary: bool,
    pub diff: FileDiffResponse,
}

impl From<FilePatch> for FilePatchResponse {
    fn from(patch: FilePatch) -> Self {
        Self {
            path: patch.path,
            kind: patch.kind.letter().into(),
            binary: patch.binary,
            diff: patch.diff.into(),
        }
    }
}

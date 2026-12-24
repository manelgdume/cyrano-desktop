use crate::response::{n32, DiffLineResponse, HunkResponse};
use cyrano_domain::entities::{DiffLine, FileDiff, Hunk};
use cyrano_domain::value_objects::LineKind;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FileDiffResponse {
    pub added: u32,
    pub removed: u32,
    pub hunks: Vec<HunkResponse>,
}

impl From<FileDiff> for FileDiffResponse {
    fn from(diff: FileDiff) -> Self {
        Self {
            added: n32(diff.added as u64),
            removed: n32(diff.removed as u64),
            hunks: diff
                .hunks
                .into_iter()
                .map(|hunk: Hunk| HunkResponse {
                    header: hunk.header,
                    lines: hunk
                        .lines
                        .into_iter()
                        .map(|line: DiffLine| DiffLineResponse {
                            kind: match line.kind {
                                LineKind::Context => "context",
                                LineKind::Added => "added",
                                LineKind::Removed => "removed",
                            }
                            .into(),
                            old_line: line.old_line.map(|number| n32(number as u64)),
                            new_line: line.new_line.map(|number| n32(number as u64)),
                            text: line.text,
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}

//! Line diffs for ToolCards, the Changes panel and manual edits.

use crate::entities::{DiffLine, FileDiff, Hunk};
use crate::request::CalculateLineDiffServiceRequest;
use crate::response::CalculateLineDiffServiceResponse;
use crate::value_objects::LineKind;
use similar::{Change, ChangeTag, DiffOp, TextDiff};

#[derive(Debug, Default, Clone, Copy)]
pub struct CalculateLineDiffService;

impl CalculateLineDiffService {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self, input: CalculateLineDiffServiceRequest<'_>) -> CalculateLineDiffServiceResponse {
        let changes = TextDiff::from_lines(input.old, input.new);
        let mut diff = FileDiff::default();
        for group in changes.grouped_ops(input.context) {
            let hunk = Self::build_hunk(&changes, &group);
            diff.added += Self::count_lines(&hunk, LineKind::Added);
            diff.removed += Self::count_lines(&hunk, LineKind::Removed);
            diff.hunks.push(hunk);
        }
        CalculateLineDiffServiceResponse { diff }
    }

    /// One group of nearby changes with its context lines.
    fn build_hunk(diff: &TextDiff<'_, '_, str>, group: &[DiffOp]) -> Hunk {
        Hunk {
            header: Self::hunk_header(group),
            lines: group
                .iter()
                .flat_map(|operation| diff.iter_changes(operation))
                .map(Self::diff_line)
                .collect(),
        }
    }

    /// `@@ -old_start,old_len +new_start,new_len @@`, 1-based.
    fn hunk_header(group: &[DiffOp]) -> String {
        let (first, last) = (&group[0], &group[group.len() - 1]);
        let old_range = first.old_range().start..last.old_range().end;
        let new_range = first.new_range().start..last.new_range().end;
        format!(
            "@@ -{},{} +{},{} @@",
            old_range.start + 1,
            old_range.len(),
            new_range.start + 1,
            new_range.len()
        )
    }

    fn diff_line(change: Change<&str>) -> DiffLine {
        DiffLine {
            kind: match change.tag() {
                ChangeTag::Equal => LineKind::Context,
                ChangeTag::Insert => LineKind::Added,
                ChangeTag::Delete => LineKind::Removed,
            },
            old_line: change.old_index().map(|index| index as u32 + 1),
            new_line: change.new_index().map(|index| index as u32 + 1),
            text: change.value().trim_end_matches(['\n', '\r']).to_string(),
        }
    }

    fn count_lines(hunk: &Hunk, kind: LineKind) -> u32 {
        hunk.lines.iter().filter(|line| line.kind == kind).count() as u32
    }
}

#[cfg(test)]
#[path = "calculate_line_diff_service_tests.rs"]
mod tests;

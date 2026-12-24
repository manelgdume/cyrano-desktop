use crate::entities::{DiffLine, FileDiff, FilePatch, Hunk};
use crate::request::ParsePatchServiceRequest;
use crate::response::ParsePatchServiceResponse;
use crate::value_objects::{ChangeKind, LineKind};

/// Reads the unified patch git prints for a commit or a stash into files, hunks and lines.
#[derive(Debug, Default, Clone, Copy)]
pub struct ParsePatchService;

impl ParsePatchService {
    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self, request: ParsePatchServiceRequest<'_>) -> ParsePatchServiceResponse {
        let ParsePatchServiceRequest { patch } = request;
        let mut files: Vec<FilePatch> = Vec::new();
        // Inside a hunk no line is a header: a removed line `-- x` only looks like one.
        let mut cursor = HunkCursor::default();
        for line in patch.split('\n') {
            if !cursor.is_done() {
                if let (Some(file), Some(read)) = (files.last_mut(), cursor.read(line)) {
                    Self::push_line(&mut file.diff, read);
                }
            } else if let Some(names) = line.strip_prefix("diff --git ") {
                files.push(Self::file(names));
            } else if let Some(file) = files.last_mut() {
                match HunkCursor::at_header(line) {
                    Some(start) => {
                        cursor = start;
                        file.diff.hunks.push(Hunk {
                            header: line.to_string(),
                            lines: Vec::new(),
                        });
                    }
                    None => Self::read_header(file, line),
                }
            }
        }
        ParsePatchServiceResponse { files }
    }

    /// A file from `a/path b/path`: without renames both paths are the same.
    fn file(names: &str) -> FilePatch {
        let names = names.trim_end_matches('\r');
        let half = names.get(names.len() / 2 + 1..).unwrap_or(names);
        let path = half.trim_matches('"');
        FilePatch {
            path: path.strip_prefix("b/").unwrap_or(path).to_string(),
            kind: ChangeKind::Modified,
            binary: false,
            diff: FileDiff::default(),
        }
    }

    fn read_header(file: &mut FilePatch, line: &str) {
        if line.starts_with("new file mode") {
            file.kind = ChangeKind::Added;
        } else if line.starts_with("deleted file mode") {
            file.kind = ChangeKind::Deleted;
        } else if line.starts_with("Binary files ") || line.starts_with("GIT binary patch") {
            file.binary = true;
        }
    }

    /// Adds a line to the last hunk.
    fn push_line(diff: &mut FileDiff, line: DiffLine) {
        diff.added += u32::from(line.kind == LineKind::Added);
        diff.removed += u32::from(line.kind == LineKind::Removed);
        if let Some(hunk) = diff.hunks.last_mut() {
            hunk.lines.push(line);
        }
    }
}

/// Where a reader is inside a hunk of a patch: the next line of the old and the new file,
/// and how many are still to come in each.
#[derive(Default)]
struct HunkCursor {
    old_line: u32,
    old_left: u32,
    new_line: u32,
    new_left: u32,
}

impl HunkCursor {
    /// At the start of the hunk that `header` opens (`@@ -1,3 +1,4 @@`); `None` when it opens
    /// none.
    fn at_header(header: &str) -> Option<Self> {
        let (old, rest) = header.strip_prefix("@@ -")?.split_once(" +")?;
        let (new, _) = rest.split_once(" @@")?;
        let (old_line, old_left) = Self::span(old)?;
        let (new_line, new_left) = Self::span(new)?;
        Some(Self {
            old_line,
            old_left,
            new_line,
            new_left,
        })
    }

    /// First line and number of lines: `1,3`, or `1` for a single line.
    fn span(text: &str) -> Option<(u32, u32)> {
        match text.split_once(',') {
            Some((first, count)) => Some((first.parse().ok()?, count.parse().ok()?)),
            None => Some((text.parse().ok()?, 1)),
        }
    }

    /// No line of the hunk is left.
    fn is_done(&self) -> bool {
        self.old_left == 0 && self.new_left == 0
    }

    /// Reads one line and moves past it. `None` for `\ No newline at end of file`.
    fn read(&mut self, line: &str) -> Option<DiffLine> {
        let (kind, text) = match line.as_bytes().first() {
            Some(b'+') => (LineKind::Added, &line[1..]),
            Some(b'-') => (LineKind::Removed, &line[1..]),
            Some(b'\\') => return None,
            Some(b' ') => (LineKind::Context, &line[1..]),
            _ => (LineKind::Context, line),
        };
        Some(DiffLine {
            kind,
            old_line: (kind != LineKind::Added)
                .then(|| Self::advance(&mut self.old_line, &mut self.old_left)),
            new_line: (kind != LineKind::Removed)
                .then(|| Self::advance(&mut self.new_line, &mut self.new_left)),
            text: text.strip_suffix('\r').unwrap_or(text).to_string(),
        })
    }

    /// The line the cursor was at, before moving on to the next one.
    fn advance(line: &mut u32, left: &mut u32) -> u32 {
        let current = *line;
        *line += 1;
        *left = left.saturating_sub(1);
        current
    }
}

#[cfg(test)]
#[path = "parse_patch_service_tests.rs"]
mod tests;

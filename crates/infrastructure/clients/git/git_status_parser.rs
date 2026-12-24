//! The output of `git status --porcelain=v2 --branch -z`.

use cyrano_domain::entities::{FileChange, RepoStatus};
use cyrano_domain::value_objects::ChangeKind;

pub(super) struct GitStatusParser;

impl GitStatusParser {
    /// Parses `git status --porcelain=v2 --branch -z`.
    pub(super) fn parse(raw: &str) -> RepoStatus {
        let mut status = RepoStatus::default();
        let mut entries = raw.split('\0');
        while let Some(entry) = entries.next() {
            match entry.as_bytes().first() {
                Some(b'#') => Self::read_header(&mut status, entry),
                Some(b'1') => status.changes.extend(Self::tracked_changes(entry, 9)),
                Some(b'2') => {
                    status.changes.extend(Self::tracked_changes(entry, 10));
                    entries.next(); // original path
                }
                Some(b'u') => {
                    if let Some(path) = entry.splitn(11, ' ').nth(10) {
                        status.changes.push(Self::change(path, ChangeKind::Conflicted));
                    }
                }
                Some(b'?') => status
                    .changes
                    .push(Self::change(&entry[2..], ChangeKind::Untracked)),
                _ => {}
            }
        }
        status
    }

    /// The staged renames in the output of `git status --porcelain=v2 -z`: the path of each file
    /// now and the one it had.
    pub(super) fn staged_renames(raw: &str) -> Vec<(&str, &str)> {
        let mut entries = raw.split('\0');
        let mut renames = Vec::new();
        while let Some(entry) = entries.next() {
            if !entry.starts_with("2 ") {
                continue;
            }
            let original = entries.next();
            if let (true, Some(path), Some(original)) =
                (entry.starts_with("2 R"), entry.splitn(10, ' ').nth(9), original)
            {
                renames.push((path, original));
            }
        }
        renames
    }

    /// A `# branch.…` line: the branch, what it follows and how far apart they are.
    fn read_header(status: &mut RepoStatus, entry: &str) {
        if let Some(branch) = entry.strip_prefix("# branch.head ") {
            status.branch = (branch != "(detached)").then(|| branch.to_string());
        } else if let Some(upstream) = entry.strip_prefix("# branch.upstream ") {
            status.upstream = Some(upstream.to_string());
        } else if let Some(counts) = entry.strip_prefix("# branch.ab ") {
            for count in counts.split_whitespace() {
                if let Some(ahead) = count.strip_prefix('+') {
                    status.ahead = ahead.parse().unwrap_or(0);
                } else if let Some(behind) = count.strip_prefix('-') {
                    status.behind = behind.parse().unwrap_or(0);
                }
            }
        }
    }

    /// The changes of a tracked file, whose entry has `field_count` fields: the second is its
    /// state in the index and in the working tree (`MM`), the last its path.
    fn tracked_changes(entry: &str, field_count: usize) -> Vec<FileChange> {
        let fields: Vec<&str> = entry.splitn(field_count, ' ').collect();
        if fields.len() != field_count {
            return Vec::new();
        }
        let path = fields[field_count - 1];
        fields[1]
            .chars()
            .zip([true, false])
            .filter_map(|(code, staged)| {
                Some(FileChange {
                    staged,
                    ..Self::change(path, Self::kind_of(code)?)
                })
            })
            .collect()
    }

    /// An unstaged change whose lines are still to be counted.
    fn change(path: &str, kind: ChangeKind) -> FileChange {
        FileChange {
            path: path.into(),
            kind,
            staged: false,
            added: 0,
            removed: 0,
        }
    }

    fn kind_of(code: char) -> Option<ChangeKind> {
        Some(match code {
            'A' => ChangeKind::Added,
            'M' | 'T' => ChangeKind::Modified,
            'D' => ChangeKind::Deleted,
            'R' | 'C' => ChangeKind::Renamed,
            'U' => ChangeKind::Conflicted,
            _ => return None,
        })
    }
}

#[cfg(test)]
#[path = "git_status_parser_tests.rs"]
mod tests;

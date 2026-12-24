use super::*;

fn parse(patch: &str) -> Vec<FilePatch> {
    let service = ParsePatchService::new();
    service.execute(ParsePatchServiceRequest { patch }).files
}

/// The only file of a patch with these hunks.
fn parse_hunks(hunks: &str) -> FilePatch {
    let header = "diff --git a/a.rs b/a.rs\nindex 1..2 100644\n--- a/a.rs\n+++ b/a.rs\n";
    parse(&format!("{header}{hunks}")).remove(0)
}

fn line(kind: LineKind, old_line: Option<u32>, new_line: Option<u32>, text: &str) -> DiffLine {
    DiffLine {
        kind,
        old_line,
        new_line,
        text: text.into(),
    }
}

#[test]
fn each_file_says_what_happened_to_it() {
    let patch = "diff --git a/src/a b.rs b/src/a b.rs\nindex 1..2 100644\n--- a/src/a b.rs\n+++ b/src/a b.rs\n\
                 @@ -1 +1,2 @@\n-one\n+two\n+three\n\
                 diff --git a/gone.txt b/gone.txt\ndeleted file mode 100644\n--- a/gone.txt\n+++ /dev/null\n@@ -1 +0,0 @@\n-x\n\
                 diff --git a/logo.png b/logo.png\nnew file mode 100644\nBinary files /dev/null and b/logo.png differ\n";

    let files = parse(patch);

    let seen: Vec<_> = files
        .iter()
        .map(|file| {
            let FileDiff { added, removed, .. } = file.diff;
            (file.path.as_str(), file.kind, file.binary, added, removed)
        })
        .collect();

    assert_eq!(
        seen,
        [
            ("src/a b.rs", ChangeKind::Modified, false, 2, 1),
            ("gone.txt", ChangeKind::Deleted, false, 0, 1),
            ("logo.png", ChangeKind::Added, true, 0, 0),
        ]
    );
}

#[test]
fn each_line_has_its_number_before_and_after() {
    let file = parse_hunks("@@ -9 +9,2 @@ fn x\n nine\n+ten\n\\ No newline at end of file\n");

    let hunk = Hunk {
        header: "@@ -9 +9,2 @@ fn x".into(),
        lines: vec![
            line(LineKind::Context, Some(9), Some(9), "nine"),
            line(LineKind::Added, None, Some(10), "ten"),
        ],
    };

    assert_eq!(file.diff.hunks, [hunk]);
}

#[test]
fn a_file_can_have_several_hunks() {
    let file = parse_hunks("@@ -1 +1 @@\n-a\n+b\n@@ -9 +9 @@\n-c\n+d\n");

    let headers: Vec<_> = file.diff.hunks.iter().map(|hunk| hunk.header.as_str()).collect();

    assert_eq!(headers, ["@@ -1 +1 @@", "@@ -9 +9 @@"]);
}

#[test]
fn a_removed_line_that_looks_like_a_header_is_still_a_line() {
    let file = parse_hunks("@@ -1,2 +1 @@\n one\n--- two\n");

    let expected = line(LineKind::Removed, Some(2), None, "-- two");

    assert_eq!(file.diff.hunks[0].lines[1], expected);
}

#[test]
fn a_line_with_a_windows_ending_comes_without_it() {
    let file = parse_hunks("@@ -0,0 +1 @@\n+one\r\n");

    assert_eq!(file.diff.hunks[0].lines[0].text, "one");
}

#[test]
fn no_patch_has_no_files() {
    assert_eq!(parse(""), []);
}

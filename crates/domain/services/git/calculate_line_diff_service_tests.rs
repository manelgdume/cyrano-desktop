use super::*;

fn diff(old: &str, new: &str, context: usize) -> FileDiff {
    let service = CalculateLineDiffService::new();
    service
        .execute(CalculateLineDiffServiceRequest { old, new, context })
        .diff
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
fn each_line_has_its_number_before_and_after() {
    let diff = diff("a\nb\nc\n", "a\nB\nc\nd\n", 1);

    let lines = vec![
        line(LineKind::Context, Some(1), Some(1), "a"),
        line(LineKind::Removed, Some(2), None, "b"),
        line(LineKind::Added, None, Some(2), "B"),
        line(LineKind::Context, Some(3), Some(3), "c"),
        line(LineKind::Added, None, Some(4), "d"),
    ];
    let hunk = Hunk {
        header: "@@ -1,3 +1,4 @@".into(),
        lines,
    };

    assert_eq!(
        diff,
        FileDiff {
            added: 2,
            removed: 1,
            hunks: vec![hunk],
        }
    );
}

#[test]
fn changes_far_apart_are_in_different_hunks() {
    let diff = diff("a\n2\n3\n4\n5\nb\n", "A\n2\n3\n4\n5\nB\n", 1);

    let headers: Vec<_> = diff.hunks.iter().map(|hunk| hunk.header.as_str()).collect();

    assert_eq!(headers, ["@@ -1,2 +1,2 @@", "@@ -5,2 +5,2 @@"]);
    assert_eq!((diff.added, diff.removed), (2, 2));
}

#[test]
fn the_text_of_a_line_comes_without_its_line_ending() {
    let diff = diff("", "a\r\n", 0);

    assert_eq!(diff.hunks[0].lines, [line(LineKind::Added, None, Some(1), "a")]);
}

#[test]
fn the_same_text_has_no_hunks() {
    let diff = diff("x\n", "x\n", 3);

    assert_eq!(diff, FileDiff::default());
}

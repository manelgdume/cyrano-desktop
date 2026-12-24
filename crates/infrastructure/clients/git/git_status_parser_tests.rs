use super::*;

#[test]
fn parses_porcelain_v2() {
    let raw = "# branch.oid abc\0# branch.head main\0# branch.upstream origin/main\0# branch.ab +2 -1\0\
               1 M. N... 100644 100644 100644 a b src/a.rs\0\
               1 .M N... 100644 100644 100644 a b src/b.rs\0\
               ? new.txt\0";

    let status = GitStatusParser::parse(raw);

    assert_eq!(status.branch.as_deref(), Some("main"));
    assert_eq!((status.ahead, status.behind), (2, 1));
    assert_eq!(status.changes.len(), 3);
    assert!(status.changes[0].staged && status.changes[0].kind == ChangeKind::Modified);
    assert!(!status.changes[1].staged);
    assert_eq!(status.changes[2].kind, ChangeKind::Untracked);
}

#[test]
fn a_renamed_file_is_not_taken_for_two() {
    let raw = "2 R. N... 100644 100644 100644 a b R100 new name.rs\0old.rs\0? c.rs\0";

    let status = GitStatusParser::parse(raw);

    let seen: Vec<_> = status
        .changes
        .iter()
        .map(|change| (change.path.as_str(), change.kind))
        .collect();
    assert_eq!(
        seen,
        [
            ("new name.rs", ChangeKind::Renamed),
            ("c.rs", ChangeKind::Untracked)
        ]
    );
    assert_eq!(GitStatusParser::staged_renames(raw), [("new name.rs", "old.rs")]);
}

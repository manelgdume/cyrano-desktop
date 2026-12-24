use super::*;

fn diff(old: &str, new: &str) -> String {
    let service = BuildUnifiedDiffService::new();
    service
        .execute(BuildUnifiedDiffServiceRequest {
            old,
            new,
            path: "x.rs",
        })
        .diff
}

#[test]
fn it_reads_as_the_one_git_prints() {
    let diff = diff("1\n2\n3\n4\na\n", "1\n2\n3\n4\nb\n");

    assert_eq!(
        diff,
        "--- a/x.rs\n+++ b/x.rs\n@@ -2,4 +2,4 @@\n 2\n 3\n 4\n-a\n+b\n"
    );
}

#[test]
fn the_same_text_has_none() {
    let diff = diff("a\n", "a\n");

    assert_eq!(diff, "");
}

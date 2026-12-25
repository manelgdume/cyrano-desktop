use super::*;

#[test]
fn keeps_what_changes_something_only() {
    let output = GitOutputLog::default();
    let done = CommandOutput {
        ok: true,
        stdout: b"done\n".to_vec(),
        stderr: String::new(),
    };

    for args in [
        &["status"][..],
        &["ls-tree", "main"],
        &["-c", "core.quotePath=false", "stash", "show"],
        &["remote"],
        &["commit", "-m", "two words"],
        &["remote", "add", "origin", "https://t@host/x"],
    ] {
        output.record("/repo", args, &done, Duration::from_millis(5));
    }

    let commands: Vec<String> = output.list().into_iter().map(|record| record.command).collect();
    assert_eq!(
        commands,
        [
            "git commit -m \"two words\"",
            "git remote add origin https://***@host/x"
        ]
    );
}

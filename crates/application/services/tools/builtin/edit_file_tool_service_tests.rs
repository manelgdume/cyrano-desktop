use super::*;
use cyrano_domain::entities::{ProjectId, Session, SessionId, ToolCallId};
use cyrano_domain::exceptions::WorkspaceError;
use cyrano_domain::ports::{MockReadFile, MockWriteFile};
use serde_json::Value;
use time::OffsetDateTime;
use uuid::Uuid;

fn session() -> Session {
    Session::new(
        SessionId(Uuid::nil()),
        ProjectId(Uuid::nil()),
        OffsetDateTime::UNIX_EPOCH,
    )
}

/// `src/a.rs`, with this text.
fn file(text: &'static str) -> MockReadFile {
    let mut read_file = MockReadFile::default();
    read_file
        .expect_execute()
        .withf(|file| file.root == "/code" && file.path == "/code/src/a.rs")
        .times(1)
        .returning(|_| Ok(text.into()));
    read_file
}

/// `src/a.rs` is left with this text.
fn written(text: &'static str) -> MockWriteFile {
    let mut write_file = MockWriteFile::default();
    write_file
        .expect_execute()
        .withf(|input| (input.root, input.path, input.content) == ("/code", "/code/src/a.rs", text))
        .times(1)
        .returning(|_| Ok(()));
    write_file
}

fn edit(old_string: &str, new_string: &str) -> Value {
    json!({"path": "src/a.rs", "old_string": old_string, "new_string": new_string})
}

fn edit_all(old_string: &str, new_string: &str) -> Value {
    let mut input = edit(old_string, new_string);
    input["replace_all"] = json!(true);
    input
}

async fn run(
    read_file: MockReadFile,
    write_file: MockWriteFile,
    input: &Value,
) -> Result<ToolOutcome, String> {
    let service = EditFileToolService::new(EditFileToolServiceDeps {
        read_file: Arc::new(read_file),
        write_file: Arc::new(write_file),
    });
    let call = ToolInvocation {
        id: ToolCallId(Uuid::nil()),
        session: &session(),
        root: "/code",
        name: "edit_file",
        input,
    };
    service.execute(call).await
}

#[tokio::test]
async fn the_text_is_replaced_once_or_everywhere() {
    for (before, input, after, content) in [
        (
            "a\nb\nc\n",
            edit("b", "x\ny"),
            "a\nx\ny\nc\n",
            "Edited src/a.rs (1 replacement).",
        ),
        (
            "a\nb\na\n",
            edit_all("a", "x"),
            "x\nb\nx\n",
            "Edited src/a.rs (2 replacements).",
        ),
        (
            "a\nb\n",
            edit("\nb", ""),
            "a\n",
            "Edited src/a.rs (1 replacement).",
        ),
    ] {
        let outcome = run(file(before), written(after), &input).await.unwrap();

        assert_eq!(outcome.content, content, "{input}");
        assert!(!outcome.is_error, "{input}");
    }
}

#[tokio::test]
async fn the_card_shows_what_changed() {
    let outcome = run(file("a\nb\n"), written("a\nx\ny\n"), &edit("b", "x\ny"))
        .await
        .unwrap();

    let hunk = json!({
        "header": "@@ -1,2 +1,3 @@",
        "lines": [
            {"kind": "context", "old_line": 1, "new_line": 1, "text": "a"},
            {"kind": "removed", "old_line": 2, "new_line": null, "text": "b"},
            {"kind": "added", "old_line": null, "new_line": 2, "text": "x"},
            {"kind": "added", "old_line": null, "new_line": 3, "text": "y"},
        ],
    });
    assert_eq!(
        outcome.meta,
        json!({"path": "src/a.rs", "added": 2, "removed": 1, "hunks": [hunk]})
    );
}

/// The model writes `\n` whatever the file has.
#[tokio::test]
async fn a_windows_file_keeps_its_line_endings() {
    let outcome = run(
        file("a\r\nb\r\nc\r\n"),
        written("x\r\ny\r\nz\r\nc\r\n"),
        &edit("a\nb", "x\ny\nz"),
    )
    .await
    .unwrap();

    assert_eq!(outcome.content, "Edited src/a.rs (1 replacement).");
}

#[tokio::test]
async fn in_a_file_with_both_line_endings_each_line_keeps_its_own() {
    let mixed = "a\r\nb\r\nc\nd\n";
    for (input, after) in [
        (edit("a\nb", "x\ny"), "x\r\ny\r\nc\nd\n"),
        (edit("c\nd", "x\ny"), "a\r\nb\r\nx\ny\n"),
    ] {
        let outcome = run(file(mixed), written(after), &input).await.unwrap();

        assert_eq!(outcome.content, "Edited src/a.rs (1 replacement).", "{input}");
    }
}

#[tokio::test]
async fn an_edit_that_is_not_clear_writes_nothing_and_says_why() {
    for (input, reason) in [
        (edit("z", "x"), "`old_string` was not found in src/a.rs"),
        (edit_all("z", "x"), "`old_string` was not found in src/a.rs"),
        (edit("a", "x"), "`old_string` matches 2 times in src/a.rs"),
    ] {
        let error = run(file("a\nb\na\n"), MockWriteFile::default(), &input)
            .await
            .unwrap_err();

        assert!(error.contains(reason), "{input}: {error}");
    }
}

#[tokio::test]
async fn an_edit_with_bad_arguments_does_not_touch_the_file() {
    for (input, reason) in [
        (edit("", "x"), "`old_string` must not be empty"),
        (
            json!({"path": "src/a.rs", "old_string": "b"}),
            "Missing or invalid `new_string`",
        ),
        (
            json!({"path": "../a.rs", "old_string": "b", "new_string": "x"}),
            "outside the workspace",
        ),
    ] {
        let error = run(MockReadFile::default(), MockWriteFile::default(), &input)
            .await
            .unwrap_err();

        assert!(error.contains(reason), "{input}: {error}");
    }
}

#[tokio::test]
async fn a_file_that_can_not_be_read_says_why() {
    let mut read_file = MockReadFile::default();
    read_file
        .expect_execute()
        .times(1)
        .returning(|_| Err(WorkspaceError::io("a.rs is a binary file")));

    let result = run(read_file, MockWriteFile::default(), &edit("a", "x")).await;

    assert_eq!(result, Err("a.rs is a binary file".into()));
}

#[tokio::test]
async fn a_file_that_can_not_be_written_says_why() {
    let mut write_file = MockWriteFile::default();
    write_file
        .expect_execute()
        .times(1)
        .returning(|_| Err(WorkspaceError::io("read-only file")));

    let result = run(file("a\n"), write_file, &edit("a", "x")).await;

    assert_eq!(result, Err("read-only file".into()));
}

use super::*;
use cyrano_domain::entities::{ProjectId, Session, SessionId, ToolCallId};
use cyrano_domain::exceptions::WorkspaceError;
use cyrano_domain::ports::{MockFileExists, MockReadFile, MockWriteFile};
use time::OffsetDateTime;
use uuid::Uuid;

fn session() -> Session {
    Session::new(
        SessionId(Uuid::nil()),
        ProjectId(Uuid::nil()),
        OffsetDateTime::UNIX_EPOCH,
    )
}

/// Whether `a.txt` is there.
fn found(exists: bool) -> MockFileExists {
    let mut file_exists = MockFileExists::default();
    file_exists
        .expect_execute()
        .withf(|file| file.root == "/code" && file.path == "/code/a.txt")
        .times(1)
        .returning(move |_| Ok(exists));
    file_exists
}

/// `a.txt` is left with two lines.
fn written() -> MockWriteFile {
    let mut write_file = MockWriteFile::default();
    write_file
        .expect_execute()
        .withf(|input| (input.root, input.path, input.content) == ("/code", "/code/a.txt", "one\ntwo\n"))
        .times(1)
        .returning(|_| Ok(()));
    write_file
}

fn two_lines() -> Value {
    json!({"path": "a.txt", "content": "one\ntwo\n"})
}

async fn run(
    file_exists: MockFileExists,
    read_file: MockReadFile,
    write_file: MockWriteFile,
    input: &Value,
) -> Result<ToolOutcome, String> {
    let service = WriteFileToolService::new(WriteFileToolServiceDeps {
        file_exists: Arc::new(file_exists),
        read_file: Arc::new(read_file),
        write_file: Arc::new(write_file),
    });
    let call = ToolInvocation {
        id: ToolCallId(Uuid::nil()),
        session: &session(),
        root: "/code",
        name: "write_file",
        input,
    };
    service.execute(call).await
}

#[tokio::test]
async fn a_new_file_is_all_added() {
    let outcome = run(found(false), MockReadFile::default(), written(), &two_lines())
        .await
        .unwrap();

    assert_eq!(outcome.content, "Created a.txt (2 lines).");
    assert_eq!(outcome.meta["path"], "a.txt");
    assert_eq!(outcome.meta["created"], true);
    assert_eq!(outcome.meta["added"], 2);
    assert_eq!(outcome.meta["removed"], 0);
}

#[tokio::test]
async fn an_overwritten_file_is_compared_with_what_it_held() {
    let mut read_file = MockReadFile::default();
    read_file
        .expect_execute()
        .withf(|file| file.root == "/code" && file.path == "/code/a.txt")
        .times(1)
        .returning(|_| Ok("one\n".into()));

    let outcome = run(found(true), read_file, written(), &two_lines())
        .await
        .unwrap();

    assert_eq!(outcome.content, "Overwrote a.txt (2 lines).");
    assert_eq!(outcome.meta["created"], false);
    assert_eq!(outcome.meta["added"], 1);
    assert_eq!(outcome.meta["removed"], 0);
}

#[tokio::test]
async fn a_file_that_can_not_be_read_is_overwritten_without_a_made_up_diff() {
    let mut read_file = MockReadFile::default();
    read_file
        .expect_execute()
        .times(1)
        .returning(|_| Err(WorkspaceError::io("a.txt is a binary file")));

    let outcome = run(found(true), read_file, written(), &two_lines())
        .await
        .unwrap();

    assert!(
        outcome.content.contains("a.txt is a binary file"),
        "{}",
        outcome.content
    );
    assert_eq!(outcome.meta, json!({"path": "a.txt", "created": false}));
}

#[tokio::test]
async fn a_write_with_bad_arguments_touches_nothing() {
    for (input, reason) in [
        (json!({"content": "x"}), "Missing or invalid `path`"),
        (json!({"path": "a.txt"}), "Missing or invalid `content`"),
        (
            json!({"path": "../a.txt", "content": "x"}),
            "outside the workspace",
        ),
    ] {
        let error = run(
            MockFileExists::default(),
            MockReadFile::default(),
            MockWriteFile::default(),
            &input,
        )
        .await
        .unwrap_err();

        assert!(error.contains(reason), "{input}: {error}");
    }
}

/// Without knowing whether there is something there, nothing is overwritten.
#[tokio::test]
async fn nothing_is_written_when_the_path_can_not_be_checked() {
    let mut file_exists = MockFileExists::default();
    file_exists
        .expect_execute()
        .times(1)
        .returning(|_| Err(WorkspaceError::io("access denied")));

    let result = run(
        file_exists,
        MockReadFile::default(),
        MockWriteFile::default(),
        &two_lines(),
    )
    .await;

    assert_eq!(result, Err("access denied".into()));
}

#[tokio::test]
async fn a_file_that_can_not_be_written_says_why() {
    let mut write_file = MockWriteFile::default();
    write_file
        .expect_execute()
        .times(1)
        .returning(|_| Err(WorkspaceError::io("disk full")));

    let result = run(found(false), MockReadFile::default(), write_file, &two_lines()).await;

    assert_eq!(result, Err("disk full".into()));
}

use super::*;
use cyrano_domain::entities::{ProjectId, Session, SessionId, ToolCallId};
use cyrano_domain::exceptions::WorkspaceError;
use cyrano_domain::ports::{MockReadBinaryFile, MockReadFile};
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
fn file(text: &str) -> MockReadFile {
    let text = text.to_string();
    let mut read_file = MockReadFile::default();
    read_file
        .expect_execute()
        .withf(|file| file.root == "/code" && file.path == "/code/src/a.rs")
        .times(1)
        .return_once(|_| Ok(text));
    read_file
}

async fn run(read_file: MockReadFile, input: &Value) -> Result<ToolOutcome, String> {
    call(read_file, MockReadBinaryFile::default(), input).await
}

async fn call(
    read_file: MockReadFile,
    read_binary_file: MockReadBinaryFile,
    input: &Value,
) -> Result<ToolOutcome, String> {
    let service = ReadFileToolService::new(ReadFileToolServiceDeps {
        read_file: Arc::new(read_file),
        read_binary_file: Arc::new(read_binary_file),
    });
    let call = ToolInvocation {
        id: ToolCallId(Uuid::nil()),
        session: &session(),
        root: "/code",
        name: "read_file",
        input,
    };
    service.execute(call).await
}

#[tokio::test]
async fn it_gives_the_lines_asked_for_with_their_numbers() {
    for (page, expected) in [
        (json!({}), "     1\ta\n     2\tb\n     3\tc\n"),
        (json!({"offset": 2}), "     2\tb\n     3\tc\n"),
        (
            json!({"offset": 0, "limit": 1}),
            "     1\ta\n… 2 more lines. Use offset=2 to continue.\n",
        ),
        (
            json!({"offset": 2, "limit": 1}),
            "     2\tb\n… 1 more lines. Use offset=3 to continue.\n",
        ),
        (json!({"offset": 3, "limit": 9}), "     3\tc\n"),
        (json!({"offset": 3, "limit": u64::MAX}), "     3\tc\n"),
        (
            json!({"offset": 4}),
            "(nothing from line 4 on: the file has 3 lines)",
        ),
        (
            json!({"offset": u64::MAX}),
            "(nothing from line 18446744073709551615 on: the file has 3 lines)",
        ),
    ] {
        let mut input = page.clone();
        input["path"] = json!("src/a.rs");

        let outcome = run(file("a\nb\nc\n"), &input).await;

        let meta = json!({"path": "src/a.rs", "lines": 3});
        assert_eq!(outcome, Ok(ToolOutcome::ok(expected, meta)), "{page}");
    }
}

#[tokio::test]
async fn a_long_file_comes_a_page_at_a_time_whatever_is_asked() {
    let text = "line\n".repeat(MAX_READ_LINES + 5);
    for input in [
        json!({"path": "src/a.rs"}),
        json!({"path": "src/a.rs", "limit": 1_000_000}),
    ] {
        let content = run(file(&text), &input).await.unwrap().content;

        assert_eq!(content.lines().count(), MAX_READ_LINES + 1, "{input}");
        assert!(
            content.ends_with("… 5 more lines. Use offset=2001 to continue.\n"),
            "{input}"
        );
    }
}

#[tokio::test]
async fn an_empty_file_says_so() {
    let outcome = run(file(""), &json!({"path": "src/a.rs"})).await.unwrap();

    assert_eq!(outcome.content, "(empty file)");
}

#[tokio::test]
async fn it_needs_a_path_in_the_workspace() {
    for (input, reason) in [
        (json!({}), "Missing or invalid `path`"),
        (json!({"path": "../a.rs"}), "outside the workspace"),
    ] {
        let error = run(MockReadFile::default(), &input).await.unwrap_err();

        assert!(error.contains(reason), "{error}");
    }
}

#[tokio::test]
async fn a_file_that_can_not_be_read_says_why() {
    let mut read_file = MockReadFile::default();
    read_file
        .expect_execute()
        .times(1)
        .returning(|_| Err(WorkspaceError::io("gone.rs: not found")));

    let result = run(read_file, &json!({"path": "gone.rs"})).await;

    assert_eq!(result, Err("gone.rs: not found".into()));
}

#[tokio::test]
async fn a_picture_is_shown_instead_of_its_text() {
    let mut read_binary_file = MockReadBinaryFile::default();
    read_binary_file
        .expect_execute()
        .withf(|file| file.root == "/code" && file.path == "/code/shots/Login.PNG")
        .times(1)
        .returning(|_| Ok(vec![1, 2]));

    let outcome = call(
        MockReadFile::default(),
        read_binary_file,
        &json!({"path": "shots/Login.PNG"}),
    )
    .await;

    let name = "shots/Login.PNG".to_string();
    let expected = ToolOutcome {
        images: vec![NewAttachment {
            name,
            data: vec![1, 2],
        }],
        ..ToolOutcome::ok("[Image shots/Login.PNG]", json!({"path": "shots/Login.PNG"}))
    };
    assert_eq!(outcome, Ok(expected));
}

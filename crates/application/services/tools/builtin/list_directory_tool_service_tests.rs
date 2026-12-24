use super::*;
use cyrano_domain::entities::{ProjectId, Session, SessionId, ToolCallId};
use cyrano_domain::exceptions::WorkspaceError;
use cyrano_domain::ports::MockListDirectory;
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

/// The folder at `path` has these entries; the ones ending in `/` are folders.
fn folder(path: &'static str, names: &'static [&'static str]) -> MockListDirectory {
    let entry = |name: &&str| DirEntry {
        name: name.trim_end_matches('/').into(),
        is_dir: name.ends_with('/'),
        size: 0,
    };
    let mut list_directory = MockListDirectory::default();
    list_directory
        .expect_execute()
        .withf(move |folder| folder.root == "/code" && folder.path == path)
        .times(1)
        .returning(move |_| Ok(names.iter().map(entry).collect()));
    list_directory
}

async fn run(list_directory: MockListDirectory, input: &Value) -> Result<ToolOutcome, String> {
    let service = ListDirectoryToolService::new(ListDirectoryToolServiceDeps {
        list_directory: Arc::new(list_directory),
    });
    let call = ToolInvocation {
        id: ToolCallId(Uuid::nil()),
        session: &session(),
        root: "/code",
        name: "list_dir",
        input,
    };
    service.execute(call).await
}

#[tokio::test]
async fn folders_go_first_and_each_kind_by_name() {
    let list_directory = folder("/code/app", &["b.rs", "src/", "a.rs", "docs/"]);

    let outcome = run(list_directory, &json!({"path": "app"})).await;

    let meta = json!({"path": "app", "entries": 4});
    assert_eq!(outcome, Ok(ToolOutcome::ok("docs/\nsrc/\na.rs\nb.rs", meta)));
}

#[tokio::test]
async fn without_a_path_it_is_the_root() {
    for input in [json!({}), json!({"path": ""}), json!({"path": "."})] {
        let outcome = run(folder("/code", &["a.rs"]), &input).await.unwrap();

        assert_eq!(outcome.content, "a.rs", "{input}");
        assert_eq!(outcome.meta["path"], ".", "{input}");
    }
}

#[tokio::test]
async fn an_empty_folder_says_so() {
    let outcome = run(folder("/code/docs", &[]), &json!({"path": "docs"})).await;

    let meta = json!({"path": "docs", "entries": 0});
    assert_eq!(outcome, Ok(ToolOutcome::ok("(empty directory)", meta)));
}

#[tokio::test]
async fn a_folder_outside_the_workspace_is_refused() {
    let error = run(MockListDirectory::default(), &json!({"path": "../other"}))
        .await
        .unwrap_err();

    assert!(error.contains("outside the workspace"), "{error}");
}

#[tokio::test]
async fn a_folder_that_can_not_be_read_says_why() {
    let mut list_directory = MockListDirectory::default();
    list_directory
        .expect_execute()
        .times(1)
        .returning(|_| Err(WorkspaceError::io("docs is not a folder")));

    let result = run(list_directory, &json!({"path": "docs"})).await;

    assert_eq!(result, Err("docs is not a folder".into()));
}

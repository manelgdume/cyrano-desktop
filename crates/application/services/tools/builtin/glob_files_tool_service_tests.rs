use super::*;
use cyrano_domain::entities::{ProjectId, Session, SessionId, ToolCallId};
use cyrano_domain::exceptions::WorkspaceError;
use cyrano_domain::ports::MockGlobFiles;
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

async fn run(glob: MockGlobFiles, input: &Value) -> Result<ToolOutcome, String> {
    let service = GlobFilesToolService::new(GlobFilesToolServiceDeps { glob: Arc::new(glob) });
    let call = ToolInvocation {
        id: ToolCallId(Uuid::nil()),
        session: &session(),
        root: "/code",
        name: "glob",
        input,
    };
    service.execute(call).await
}

#[tokio::test]
async fn it_lists_the_files_or_says_there_are_none() {
    for (found, content) in [
        (vec!["a.rs", "src/b.rs"], "a.rs\nsrc/b.rs"),
        (vec![], "No files found."),
    ] {
        let files: Vec<_> = found.iter().map(ToString::to_string).collect();
        let mut glob = MockGlobFiles::default();
        glob.expect_execute()
            .withf(|input| (input.root, input.pattern, input.limit) == ("/code", "*.rs", 500))
            .times(1)
            .return_once(|_| Ok(files));

        let outcome = run(glob, &json!({"pattern": "*.rs"})).await;

        let meta = json!({"pattern": "*.rs", "matches": found.len()});
        assert_eq!(outcome, Ok(ToolOutcome::ok(content, meta)));
    }
}

#[tokio::test]
async fn it_needs_a_pattern() {
    let error = run(MockGlobFiles::default(), &json!({})).await.unwrap_err();

    assert!(error.contains("Missing or invalid `pattern`"), "{error}");
}

#[tokio::test]
async fn a_pattern_that_is_not_valid_says_why() {
    let mut glob = MockGlobFiles::default();
    glob.expect_execute()
        .times(1)
        .returning(|_| Err(WorkspaceError::io("unclosed character class")));

    let result = run(glob, &json!({"pattern": "[a"})).await;

    assert_eq!(result, Err("unclosed character class".into()));
}

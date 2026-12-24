use super::*;
use cyrano_domain::entities::{ProjectId, Session, SessionId, ToolCallId};
use cyrano_domain::exceptions::WorkspaceError;
use cyrano_domain::ports::MockGrepFiles;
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

fn found(path: &str, line: u64, text: &str) -> GrepMatch {
    GrepMatch {
        path: path.into(),
        line,
        text: text.into(),
    }
}

async fn run(grep: MockGrepFiles, input: &Value) -> Result<ToolOutcome, String> {
    let service = GrepFilesToolService::new(GrepFilesToolServiceDeps { grep: Arc::new(grep) });
    let call = ToolInvocation {
        id: ToolCallId(Uuid::nil()),
        session: &session(),
        root: "/code",
        name: "grep",
        input,
    };
    service.execute(call).await
}

#[tokio::test]
async fn each_match_says_where_it_is() {
    let mut grep = MockGrepFiles::default();
    grep.expect_execute()
        .withf(|input| {
            (input.root, input.pattern) == ("/code", "x")
                && (input.include, input.limit) == (Some("*.rs"), 300)
        })
        .times(1)
        .returning(|_| {
            Ok(vec![
                found("b.rs", 7, "  let x;\r"),
                found("a.rs", 1, "x"),
                found("b.rs", 9, "x "),
            ])
        });

    let outcome = run(grep, &json!({"pattern": "x", "include": "*.rs"})).await;

    let content = "b.rs:7:   let x;\na.rs:1: x\nb.rs:9: x";
    let meta = json!({"pattern": "x", "matches": 3, "files": 2});
    assert_eq!(outcome, Ok(ToolOutcome::ok(content, meta)));
}

#[tokio::test]
async fn finding_nothing_is_not_an_error_and_a_blank_filter_is_none() {
    let mut grep = MockGrepFiles::default();
    grep.expect_execute()
        .withf(|input| input.include.is_none())
        .times(1)
        .returning(|_| Ok(Vec::new()));

    let outcome = run(grep, &json!({"pattern": "x", "include": ""})).await;

    let meta = json!({"pattern": "x", "matches": 0, "files": 0});
    assert_eq!(outcome, Ok(ToolOutcome::ok("No matches.", meta)));
}

#[tokio::test]
async fn it_needs_a_pattern() {
    let error = run(MockGrepFiles::default(), &json!({"include": "*.rs"}))
        .await
        .unwrap_err();

    assert!(error.contains("Missing or invalid `pattern`"), "{error}");
}

#[tokio::test]
async fn a_pattern_that_is_not_valid_says_why() {
    let mut grep = MockGrepFiles::default();
    grep.expect_execute()
        .times(1)
        .returning(|_| Err(WorkspaceError::io("unclosed group")));

    let result = run(grep, &json!({"pattern": "("})).await;

    assert_eq!(result, Err("unclosed group".into()));
}

use super::*;
use cyrano_domain::entities::{ProjectId, Session, SessionId, ToolCallId};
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

async fn run(input: &Value) -> Result<ToolOutcome, String> {
    let service = UpdateTasksToolService::new();
    let call = ToolInvocation {
        id: ToolCallId(Uuid::nil()),
        session: &session(),
        root: "/code",
        name: "update_tasks",
        input,
    };
    service.execute(call).await
}

#[tokio::test]
async fn the_user_gets_the_list_and_the_model_goes_on() {
    let tasks = json!({"tasks": [
        {"content": "Read", "status": "done"},
        {"content": "Fix", "status": "in_progress"},
    ]});

    let outcome = run(&tasks).await;

    let expected = ToolOutcome::ok("The user sees the list: 1 of 2 done.", tasks);
    assert_eq!(outcome, Ok(expected));
}

#[tokio::test]
async fn it_needs_the_tasks() {
    let error = run(&json!({})).await.unwrap_err();

    assert!(error.contains("`tasks`"), "{error}");
}

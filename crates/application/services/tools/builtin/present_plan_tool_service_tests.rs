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
    let service = PresentPlanToolService::new();
    let call = ToolInvocation {
        id: ToolCallId(Uuid::nil()),
        session: &session(),
        root: "/code",
        name: "present_plan",
        input,
    };
    service.execute(call).await
}

#[tokio::test]
async fn the_plan_is_shown_and_the_turn_ends() {
    let outcome = run(&json!({"plan": "1. Fix it"})).await.unwrap();

    assert_eq!(outcome.meta, json!({"plan": "1. Fix it"}));
    assert_eq!(outcome.ends_turn, Some(TurnEnd::PlanPresented));
    assert!(!outcome.is_error);
    assert!(outcome.content.contains("Stop here"), "{}", outcome.content);
}

#[tokio::test]
async fn it_needs_a_plan() {
    let error = run(&json!({})).await.unwrap_err();

    assert!(error.contains("Missing or invalid `plan`"), "{error}");
}

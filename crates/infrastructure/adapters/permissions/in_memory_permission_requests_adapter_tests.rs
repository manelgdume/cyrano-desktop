use super::*;
use cyrano_domain::entities::ToolCallId;
use cyrano_domain::value_objects::ToolKind;
use serde_json::json;
use uuid::Uuid;

const MINE: SessionId = SessionId(Uuid::from_u128(1));
const OTHER: SessionId = SessionId(Uuid::from_u128(2));
const FIRST: PermissionRequestId = PermissionRequestId(Uuid::from_u128(11));
const SECOND: PermissionRequestId = PermissionRequestId(Uuid::from_u128(12));

fn request(id: PermissionRequestId, session_id: SessionId) -> PermissionRequest {
    PermissionRequest {
        id,
        session_id,
        subagent: None,
        tool_call_id: ToolCallId(Uuid::nil()),
        tool: "bash".into(),
        kind: ToolKind::Bash,
        summary: "make".into(),
        input: json!({"command": "make"}),
        rule_pattern: Some("make".into()),
    }
}

/// `FIRST` waits in `MINE` and `SECOND` in `OTHER`.
fn requests() -> InMemoryPermissionRequestsAdapter {
    let requests = InMemoryPermissionRequestsAdapter::new();
    RegisterPermissionRequest::execute(&requests, request(FIRST, MINE));
    RegisterPermissionRequest::execute(&requests, request(SECOND, OTHER));
    requests
}

fn pending(requests: &InMemoryPermissionRequestsAdapter, session_id: SessionId) -> Vec<PermissionRequestId> {
    let pending = ListPendingPermissions::execute(requests, session_id);
    pending.into_iter().map(|request| request.id).collect()
}

fn answer(
    requests: &InMemoryPermissionRequestsAdapter,
    id: PermissionRequestId,
) -> Option<PermissionRequest> {
    let decision = PermissionDecision::AlwaysAllow;
    AnswerPermissionRequest::execute(requests, AnswerPermissionRequestInput { id, decision })
}

#[tokio::test]
async fn the_answer_reaches_who_waits_for_it() {
    let requests = requests();

    // The answer comes once the wait has begun.
    let (decision, answered) = tokio::join!(WaitPermissionDecision::execute(&requests, FIRST), async {
        answer(&requests, FIRST)
    });

    assert_eq!(decision, Some(PermissionDecision::AlwaysAllow));
    assert_eq!(answered, Some(request(FIRST, MINE)));
    assert_eq!(pending(&requests, MINE), []);
    assert_eq!(pending(&requests, OTHER), [SECOND]);
}

/// The user can be faster than the agent.
#[tokio::test]
async fn an_answer_given_before_the_wait_is_not_lost() {
    let requests = requests();
    assert_eq!(answer(&requests, FIRST), Some(request(FIRST, MINE)));
    assert_eq!(pending(&requests, MINE), []);

    let decision = WaitPermissionDecision::execute(&requests, FIRST).await;

    assert_eq!(decision, Some(PermissionDecision::AlwaysAllow));
    assert_eq!(WaitPermissionDecision::execute(&requests, FIRST).await, None);
}

#[test]
fn only_a_waiting_request_can_be_answered_and_once() {
    let requests = requests();

    assert_eq!(answer(&requests, PermissionRequestId(Uuid::nil())), None);
    assert!(answer(&requests, FIRST).is_some());
    assert_eq!(answer(&requests, FIRST), None);
}

#[tokio::test]
async fn dropping_a_session_ends_its_waits_without_an_answer() {
    let requests = requests();

    let (decision, ()) = tokio::join!(WaitPermissionDecision::execute(&requests, FIRST), async {
        DropSessionPermissions::execute(&requests, MINE);
    });

    assert_eq!(decision, None);
    assert_eq!(pending(&requests, MINE), []);
    assert_eq!(pending(&requests, OTHER), [SECOND]);
}

#[tokio::test]
async fn nobody_waits_for_a_request_that_was_never_made() {
    let missing = PermissionRequestId(Uuid::nil());

    assert_eq!(WaitPermissionDecision::execute(&requests(), missing).await, None);
}

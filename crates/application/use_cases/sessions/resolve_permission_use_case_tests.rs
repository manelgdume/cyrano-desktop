use super::*;
use cyrano_domain::entities::{PermissionRequest, PermissionRequestId, SessionId, ToolCallId};
use cyrano_domain::ports::MockAnswerPermissionRequest;
use cyrano_domain::value_objects::{PermissionDecision, ToolKind};
use cyrano_shared::errors::ErrorKind;
use mockall::predicate::eq;
use serde_json::json;
use uuid::Uuid;

const REQUEST: PermissionRequestId = PermissionRequestId(Uuid::from_u128(1));

fn waiting() -> PermissionRequest {
    PermissionRequest {
        id: REQUEST,
        session_id: SessionId(Uuid::nil()),
        subagent: None,
        tool_call_id: ToolCallId(Uuid::nil()),
        tool: "run_bash".into(),
        kind: ToolKind::Bash,
        summary: "make".into(),
        input: json!({}),
        rule_pattern: None,
    }
}

/// Answers `REQUEST`, which may be waiting or not.
fn resolve(decision: PermissionDecision, found: Option<PermissionRequest>) -> Result<(), DomainError> {
    let mut answer = MockAnswerPermissionRequest::default();
    answer
        .expect_execute()
        .with(eq(AnswerPermissionRequestInput {
            id: REQUEST,
            decision,
        }))
        .times(1)
        .return_const(found);
    let use_case = ResolvePermissionUseCase::new(ResolvePermissionUseCaseDeps {
        answer: Arc::new(answer),
    });
    use_case.execute(ResolvePermissionUseCaseRequest {
        id: REQUEST,
        decision,
    })
}

#[test]
fn the_request_that_waits_gets_the_answer() {
    for decision in PermissionDecision::ALL {
        assert_eq!(resolve(decision, Some(waiting())), Ok(()), "{decision}");
    }
}

#[test]
fn one_that_no_longer_waits_is_not_found() {
    let error = resolve(PermissionDecision::Allow, None).unwrap_err();

    assert_eq!(error.kind, ErrorKind::NotFound);
}

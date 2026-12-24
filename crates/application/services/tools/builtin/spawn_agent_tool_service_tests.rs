use super::*;
use cyrano_domain::entities::{ProjectId, Session, SessionId, ToolCallId};
use cyrano_domain::ports::MockRunSubagent;
use cyrano_domain::value_objects::TurnEnd;
use cyrano_shared::errors::{DomainError, ErrorKind};
use serde_json::Value;
use time::OffsetDateTime;
use uuid::Uuid;

const CALL: ToolCallId = ToolCallId(Uuid::from_u128(1));

fn session(agent_mode: AgentMode) -> Session {
    let (id, project_id) = (SessionId(Uuid::nil()), ProjectId(Uuid::nil()));
    Session {
        agent_mode,
        ..Session::new(id, project_id, OffsetDateTime::UNIX_EPOCH)
    }
}

fn input(access: &str) -> Value {
    json!({"title": "Find uses", "task": "Find who calls it.", "access": access})
}

/// Calls the tool in this mode.
async fn call(
    run_subagent: MockRunSubagent,
    agent_mode: AgentMode,
    input: Value,
) -> Result<ToolOutcome, String> {
    let service = SpawnAgentToolService::new(SpawnAgentToolServiceDeps {
        run_subagent: Arc::new(run_subagent),
    });
    let call = ToolInvocation {
        id: CALL,
        session: &session(agent_mode),
        root: "/code",
        name: "spawn_agent",
        input: &input,
    };
    service.execute(call).await
}

/// The subagent runs once, and gives this back.
fn answers(result: Result<SubagentReport, DomainError>) -> MockRunSubagent {
    let mut run_subagent = MockRunSubagent::default();
    run_subagent
        .expect_execute()
        .withf(|input| {
            input.call_id == CALL
                && *input.parent == session(input.parent.agent_mode)
                && input.task.prompt == "Find who calls it."
        })
        .times(1)
        .return_once(|_| result);
    run_subagent
}

fn report(end: AgentRunEnd) -> SubagentReport {
    SubagentReport {
        end,
        text: Some("Two callers.".into()),
        edited: true,
        tokens: 220,
    }
}

#[tokio::test]
async fn the_report_is_the_result_of_the_call() {
    let run_subagent = answers(Ok(report(AgentRunEnd::ReadyForReview)));

    let outcome = call(run_subagent, AgentMode::Agent, input("edit")).await;

    let expected = ToolOutcome::ok("Two callers.", json!({"edited": true, "tokens": 220}));
    assert_eq!(outcome, Ok(expected));
}

/// What it did up to then is not lost, nor that it changed files.
#[tokio::test]
async fn a_subagent_that_did_not_finish_says_why() {
    let message = "no key".to_string();
    let reason = Some("unsafe".to_string());
    for (end, why) in [
        (AgentRunEnd::StepLimit, "too many steps"),
        (AgentRunEnd::OutputLimit, "cut off"),
        (AgentRunEnd::Declined { reason }, "unsafe"),
        (AgentRunEnd::Declined { reason: None }, "declined the task"),
        (AgentRunEnd::Failed { message }, "no key"),
    ] {
        let outcome = call(answers(Ok(report(end))), AgentMode::Agent, input("read"))
            .await
            .unwrap();

        assert!(outcome.is_error, "{why}");
        assert_eq!(outcome.meta["edited"], true, "{why}");
        for part in [why, "Two callers."] {
            assert!(outcome.content.contains(part), "{}", outcome.content);
        }
    }
}

#[tokio::test]
async fn a_subagent_that_is_stopped_ends_the_turn_of_its_parent() {
    let run_subagent = answers(Ok(report(AgentRunEnd::Stopped)));

    let outcome = call(run_subagent, AgentMode::Agent, input("read")).await.unwrap();

    assert_eq!(outcome.ends_turn, Some(TurnEnd::Stopped));
    assert_eq!(outcome.meta["edited"], true);
}

#[tokio::test]
async fn only_agent_mode_starts_subagents_that_edit() {
    for mode in [AgentMode::Ask, AgentMode::Plan] {
        let refused = call(MockRunSubagent::default(), mode, input("edit")).await;
        let reads = call(answers(Ok(report(AgentRunEnd::Replied))), mode, input("read")).await;

        let error = refused.unwrap_err();
        assert!(error.contains("only have `read` access"), "{error}");
        assert!(!reads.unwrap().is_error, "{mode:?}");
    }
}

#[tokio::test]
async fn a_subagent_that_can_not_start_is_an_error_for_the_model() {
    let failure = DomainError::new(ErrorKind::Unavailable, "disk full");

    let error = call(answers(Err(failure)), AgentMode::Agent, input("read"))
        .await
        .unwrap_err();

    assert!(error.contains("disk full"), "{error}");
}

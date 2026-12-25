use super::*;
use cyrano_domain::entities::{CommandOutput, ProjectId, Session, SessionId, ToolCallId};
use cyrano_domain::exceptions::ProcessError;
use cyrano_domain::ports::MockStopCommand;
use cyrano_domain::value_objects::CommandState;
use mockall::predicate::eq;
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

fn output(state: CommandState) -> CommandOutput {
    CommandOutput {
        command: "pnpm dev".into(),
        text: "ready".into(),
        is_cut: false,
        state,
    }
}

async fn run(stop_command: MockStopCommand, input: &Value) -> Result<ToolOutcome, String> {
    let service = StopCommandToolService::new(StopCommandToolServiceDeps {
        stop_command: Arc::new(stop_command),
    });
    let call = ToolInvocation {
        id: ToolCallId(Uuid::nil()),
        session: &session(),
        root: "/code",
        name: "stop_command",
        input,
    };
    service.execute(call).await
}

#[tokio::test]
async fn the_command_ends_and_the_model_reads_the_last_it_said() {
    let mut stop_command = MockStopCommand::default();
    stop_command
        .expect_execute()
        .with(eq(StopCommandInput {
            session_id: session().id,
            number: 2,
        }))
        .times(1)
        .returning(|_| Ok(output(CommandState::Ended { exit_code: None })));

    let outcome = run(stop_command, &json!({"command_id": 2})).await;

    let expected = ToolOutcome::ok("ready\n[command 2 was stopped]", json!({"command": "pnpm dev"}));
    assert_eq!(outcome, Ok(expected));
}

#[tokio::test]
async fn a_command_that_is_not_there_says_so() {
    let mut stop_command = MockStopCommand::default();
    stop_command
        .expect_execute()
        .times(1)
        .returning(|input| Err(ProcessError::CommandNotFound(input.number)));

    let error = run(stop_command, &json!({"command_id": 9})).await.unwrap_err();

    assert!(error.contains("no command 9"), "{error}");
}

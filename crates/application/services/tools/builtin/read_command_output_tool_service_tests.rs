use super::*;
use cyrano_domain::entities::{CommandOutput, ProjectId, Session, SessionId, ToolCallId};
use cyrano_domain::ports::MockReadCommandOutput;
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

async fn run(read_output: MockReadCommandOutput, input: &Value) -> Result<ToolOutcome, String> {
    let service = ReadCommandOutputToolService::new(ReadCommandOutputToolServiceDeps {
        read_output: Arc::new(read_output),
    });
    let call = ToolInvocation {
        id: ToolCallId(Uuid::nil()),
        session: &session(),
        root: "/code",
        name: "read_command_output",
        input,
    };
    service.execute(call).await
}

#[tokio::test]
async fn the_model_reads_it_after_the_wait_it_asks_for() {
    for (asked, waited) in [
        (json!(null), 0),
        (json!(5_000), 5_000),
        (json!(9_000_000), 300_000),
    ] {
        let mut read_output = MockReadCommandOutput::default();
        read_output
            .expect_execute()
            .with(eq(ReadCommandOutputInput {
                session_id: session().id,
                number: 2,
                wait: Duration::from_millis(waited),
            }))
            .times(1)
            .returning(|_| Ok(output(CommandState::Ended { exit_code: Some(1) })));

        let outcome = run(read_output, &json!({"command_id": 2, "wait_ms": asked})).await;

        let expected = ToolOutcome::ok(
            "ready\n[command 2 ended with exit code 1]",
            json!({"command": "pnpm dev", "exit_code": 1}),
        );
        assert_eq!(outcome, Ok(expected), "{asked}");
    }
}

#[tokio::test]
async fn it_needs_to_know_which_command() {
    let error = run(MockReadCommandOutput::default(), &json!({}))
        .await
        .unwrap_err();

    assert!(error.contains("`command_id`"), "{error}");
}

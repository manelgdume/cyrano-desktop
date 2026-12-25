use super::*;
use cyrano_domain::entities::{CommandOutput, ProjectId, Session, SessionId, ToolCallId};
use cyrano_domain::exceptions::ProcessError;
use cyrano_domain::ports::{MockReadCommandOutput, MockRunProcess, MockStartCommand};
use cyrano_domain::value_objects::CommandState;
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

fn exit(exit_code: Option<i32>, stdout: &str, stderr: &str) -> ProcessOutput {
    ProcessOutput {
        stdout: stdout.into(),
        stderr: stderr.into(),
        exit_code,
        timed_out: false,
    }
}

/// `make` runs in the workspace for at most this long, and ends like this.
fn make(timeout_ms: u64, end: ProcessOutput) -> MockRunProcess {
    let mut run_process = MockRunProcess::default();
    run_process
        .expect_execute()
        .withf(move |input| {
            (input.command, input.cwd, input.timeout_ms) == ("make", "/code", timeout_ms)
                && input.env.is_empty()
        })
        .times(1)
        .return_once(|_| Ok(end));
    run_process
}

async fn run(run_process: MockRunProcess, input: &Value) -> Result<ToolOutcome, String> {
    call(
        RunBashToolServiceDeps {
            run_process: Arc::new(run_process),
            start_command: Arc::new(MockStartCommand::default()),
            read_output: Arc::new(MockReadCommandOutput::default()),
        },
        input,
    )
    .await
}

async fn call(deps: RunBashToolServiceDeps, input: &Value) -> Result<ToolOutcome, String> {
    let service = RunBashToolService::new(deps);
    let call = ToolInvocation {
        id: ToolCallId(Uuid::nil()),
        session: &session(),
        root: "/code",
        name: "bash",
        input,
    };
    service.execute(call).await
}

#[tokio::test]
async fn the_model_reads_what_was_printed_and_how_it_ended() {
    let timed_out = ProcessOutput {
        timed_out: true,
        ..exit(None, "working", "")
    };
    for (end, content, is_error) in [
        (exit(Some(0), "built\n", ""), "built\n", false),
        (exit(Some(0), "built", "a warning"), "built\na warning", false),
        (exit(Some(0), "built\n", "a warning"), "built\na warning", false),
        (exit(Some(0), " \n", ""), "(no output)", false),
        (exit(Some(2), "", "no rule\n"), "no rule\n\n[exit code 2]", true),
        (exit(Some(1), "", ""), "(no output)\n[exit code 1]", true),
        (exit(None, "half\n", ""), "half\n\n[killed before it ended]", true),
        (timed_out, "working\n[timed out after 5000 ms]", true),
    ] {
        let input = json!({"command": "make", "timeout_ms": 5000});

        let outcome = run(make(5000, end.clone()), &input).await;

        let expected = ToolOutcome {
            content: content.into(),
            is_error,
            meta: json!({"command": "make", "exit_code": end.exit_code, "timed_out": end.timed_out}),
            ends_turn: None,
            images: vec![],
        };
        assert_eq!(outcome, Ok(expected), "{end:?}");
    }
}

#[tokio::test]
async fn a_command_gets_from_a_second_to_ten_minutes() {
    for (asked, expected) in [
        (json!(null), 120_000),
        (json!(5_000), 5_000),
        (json!(0), 1_000),
        (json!(3_600_000), 600_000),
    ] {
        let run_process = make(expected, exit(Some(0), "built", ""));

        let outcome = run(run_process, &json!({"command": "make", "timeout_ms": asked})).await;

        assert_eq!(outcome.unwrap().content, "built", "{asked}");
    }
}

#[tokio::test]
async fn it_needs_a_command() {
    let error = run(MockRunProcess::default(), &json!({})).await.unwrap_err();

    assert!(error.contains("Missing or invalid `command`"), "{error}");
}

#[tokio::test]
async fn a_command_that_can_not_run_says_why() {
    let mut run_process = MockRunProcess::default();
    run_process
        .expect_execute()
        .times(1)
        .returning(|_| Err(ProcessError::failed("no shell")));

    let result = run(run_process, &json!({"command": "make"})).await;

    assert_eq!(result, Err("no shell".into()));
}

/// One that fails at once does not look like it works.
#[tokio::test]
async fn a_background_command_gives_its_number_and_the_first_it_says() {
    let failed = CommandState::Ended { exit_code: Some(1) };
    for (state, is_error, exit_code) in [(CommandState::Running, false, None), (failed, true, Some(1))] {
        let mut start_command = MockStartCommand::default();
        start_command
            .expect_execute()
            .withf(|input| (input.command, input.cwd) == ("pnpm dev", "/code"))
            .times(1)
            .returning(|_| Ok(3));
        let mut read_output = MockReadCommandOutput::default();
        read_output
            .expect_execute()
            .withf(|input| input.number == 3 && input.session_id == session().id)
            .times(1)
            .returning(move |_| {
                Ok(CommandOutput {
                    command: "pnpm dev".into(),
                    text: "vite".into(),
                    is_cut: false,
                    state,
                })
            });
        let deps = RunBashToolServiceDeps {
            run_process: Arc::new(MockRunProcess::default()),
            start_command: Arc::new(start_command),
            read_output: Arc::new(read_output),
        };

        let outcome = call(deps, &json!({"command": "pnpm dev", "background": true}))
            .await
            .unwrap();

        assert!(
            outcome.content.starts_with("vite\n[command 3 "),
            "{}",
            outcome.content
        );
        assert_eq!(outcome.is_error, is_error, "{state:?}");
        let meta = json!({"command": "pnpm dev", "exit_code": exit_code, "background": true});
        assert_eq!(outcome.meta, meta);
    }
}

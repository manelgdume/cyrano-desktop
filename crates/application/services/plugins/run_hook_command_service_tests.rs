use super::*;
use cyrano_domain::entities::ProcessOutput;
use cyrano_domain::exceptions::{ProcessError, ProcessResult};
use cyrano_domain::ports::MockRunProcess;

fn exit(exit_code: Option<i32>, stdout: &str, stderr: &str) -> ProcessOutput {
    ProcessOutput {
        stdout: stdout.into(),
        stderr: stderr.into(),
        exit_code,
        timed_out: false,
    }
}

/// A command that ends like this.
fn process(end: ProcessResult<ProcessOutput>) -> MockRunProcess {
    let mut process = MockRunProcess::default();
    process.expect_execute().times(1).return_const(end);
    process
}

async fn run(process: MockRunProcess) -> Result<(), String> {
    let service = RunHookCommandService::new(RunHookCommandServiceDeps {
        process: Arc::new(process),
    });
    let request = RunHookCommandServiceRequest {
        command: "./hook",
        folder: "/code/api",
        timeout_ms: 7,
        env: &[("CYRANO_TOOL".into(), "bash".into())],
    };
    service.execute(request).await
}

#[tokio::test]
async fn it_runs_where_and_with_what_it_is_told() {
    let mut process = MockRunProcess::default();
    process
        .expect_execute()
        .withf(|input| {
            (input.command, input.cwd, input.timeout_ms) == ("./hook", "/code/api", 7)
                && input.env == [("CYRANO_TOOL".to_string(), "bash".to_string())]
        })
        .times(1)
        .returning(|_| Ok(exit(Some(0), "fine\n", "a warning")));

    let result = run(process).await;

    assert_eq!(result, Ok(()));
}

#[tokio::test]
async fn a_hook_that_fails_says_why() {
    let timed_out = ProcessOutput {
        timed_out: true,
        ..exit(None, "working", "")
    };
    for (end, reason) in [
        (Ok(exit(Some(1), "out", " not on main \n")), "not on main"),
        (Ok(exit(Some(1), " only out ", " \n")), "only out"),
        (Ok(exit(Some(3), "", " \n")), "it failed with exit code 3"),
        (Ok(exit(None, "", "")), "it was killed"),
        (Ok(timed_out), "hook timed out"),
        (Err(ProcessError::failed("no shell")), "no shell"),
    ] {
        let result = run(process(end)).await;

        assert_eq!(result, Err(reason.into()));
    }
}

#[tokio::test]
async fn a_long_reason_is_cut_between_characters() {
    let end = Ok(exit(Some(1), "", &"ñ".repeat(2_001)));

    let result = run(process(end)).await;

    assert_eq!(result, Err("ñ".repeat(2_000)));
}

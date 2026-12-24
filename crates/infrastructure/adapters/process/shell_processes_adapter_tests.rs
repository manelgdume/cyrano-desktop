use super::*;

async fn run(command: &str, timeout_ms: u64) -> ProcessOutput {
    let folder = std::env::temp_dir();
    let input = RunProcessInput {
        command,
        cwd: &folder.to_string_lossy(),
        timeout_ms,
        env: &[("CYRANO_TEST".into(), "from outside".into())],
    };
    ShellProcessesAdapter::new().execute(input).await.unwrap()
}

#[tokio::test]
async fn gives_what_the_command_said_with_the_environment_it_was_given() {
    let command = if cfg!(windows) {
        "echo $env:CYRANO_TEST"
    } else {
        "echo $CYRANO_TEST"
    };

    let output = run(command, 30_000).await;

    assert_eq!(output.stdout.trim(), "from outside", "{output:?}");
}

#[tokio::test]
async fn reports_exit_codes() {
    for (command, code) in [("echo hello", 0), ("exit 3", 3)] {
        assert_eq!(run(command, 30_000).await.exit_code, Some(code), "{command}");
    }
}

#[tokio::test]
async fn a_command_that_takes_too_long_is_stopped() {
    let output = run("sleep 60", 200).await;

    assert!(output.timed_out);
    assert_eq!(output.exit_code, None);
}

#[tokio::test]
async fn only_the_start_of_a_long_output_is_kept() {
    let long = vec![b'x'; ShellProcessesAdapter::MAX_CAPTURE + 10_000];

    let kept = ShellProcessesAdapter::read_capped(long.as_slice()).await;

    assert_eq!(kept.len(), ShellProcessesAdapter::MAX_CAPTURE);
}

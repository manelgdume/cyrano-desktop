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

    let kept = Captured::default();
    ShellProcessesAdapter::capture(long.as_slice(), kept.clone()).await;

    assert_eq!(kept.lock().unwrap().len(), ShellProcessesAdapter::MAX_CAPTURE);
}

/// A server left running keeps the output open.
#[tokio::test]
async fn a_command_that_leaves_a_program_running_does_not_wait_for_it() {
    let command = if cfg!(windows) {
        "echo ready; Start-Process -NoNewWindow powershell '-Command', 'Start-Sleep 20'"
    } else {
        "echo ready; sleep 20 &"
    };

    let output = run(command, 15_000).await;

    assert_eq!((output.stdout.trim(), output.timed_out), ("ready", false));
}

use super::*;
use uuid::Uuid;

const SESSION: SessionId = SessionId(Uuid::from_u128(1));
/// How long what should happen may take.
const LIMIT: Duration = Duration::from_secs(20);

async fn start(commands: &BackgroundCommandsAdapter, command: &str) -> u32 {
    let folder = std::env::temp_dir();
    let input = StartCommandInput {
        session_id: SESSION,
        command,
        cwd: &folder.to_string_lossy(),
    };
    StartCommand::execute(commands, input).await.unwrap()
}

async fn read(commands: &BackgroundCommandsAdapter, number: u32, wait: Duration) -> CommandOutput {
    let input = ReadCommandOutputInput {
        session_id: SESSION,
        number,
        wait,
    };
    ReadCommandOutput::execute(commands, input).await.unwrap()
}

#[tokio::test]
async fn a_command_that_ends_tells_how_and_what_it_printed_once() {
    let commands = BackgroundCommandsAdapter::new();
    let number = start(&commands, "echo built; exit 3").await;

    let output = read(&commands, number, LIMIT).await;
    let again = read(&commands, number, Duration::ZERO).await;

    let ended = CommandState::Ended { exit_code: Some(3) };
    assert_eq!((output.text.trim(), output.state), ("built", ended));
    assert_eq!((again.text.as_str(), again.state), ("", ended));
}

/// Whether the program with that id is running.
fn is_running(id: &str) -> bool {
    let (program, arguments) = if cfg!(windows) {
        (
            "powershell.exe",
            vec!["-NoProfile", "-Command", "Get-Process -Id", id],
        )
    } else {
        ("kill", vec!["-0", id])
    };
    let output = std::process::Command::new(program).args(arguments).output();
    output.unwrap().status.success()
}

/// Killing the shell alone would leave the server it started.
#[tokio::test]
async fn a_command_goes_on_until_it_is_stopped_with_all_it_started() {
    let commands = BackgroundCommandsAdapter::new();
    let program = if cfg!(windows) {
        "powershell -NoProfile -Command '$PID; Start-Sleep 60'"
    } else {
        "sh -c 'echo $$; sleep 60; true'"
    };
    let number = start(&commands, program).await;
    let mut id = String::new();
    while id.is_empty() {
        let output = read(&commands, number, Duration::from_millis(200)).await;
        assert_eq!(output.state, CommandState::Running);
        id = output.text.trim().to_string();
    }
    assert!(is_running(&id));

    let input = StopCommandInput {
        session_id: SESSION,
        number,
    };
    let stopped = StopCommand::execute(&commands, input).await.unwrap();

    assert!(matches!(stopped.state, CommandState::Ended { .. }), "{stopped:?}");
    assert!(!is_running(&id));
}

#[tokio::test]
async fn the_commands_of_a_session_end_with_it() {
    let commands = BackgroundCommandsAdapter::new();
    let number = start(&commands, "sleep 60").await;
    let command = commands.find(SESSION, number).unwrap();

    StopSessionCommands::execute(&commands, SESSION).await;

    assert!(matches!(*command.state.borrow(), CommandState::Ended { .. }));
    let gone = commands.find(SESSION, number).err();
    assert_eq!(gone, Some(ProcessError::CommandNotFound(number)));
}

#[tokio::test]
async fn all_end_when_the_app_closes() {
    let commands = BackgroundCommandsAdapter::new();
    let number = start(&commands, "sleep 60").await;
    let command = commands.find(SESSION, number).unwrap();

    StopAllCommands::execute(&commands);

    command.wait(LIMIT).await;
    assert!(matches!(*command.state.borrow(), CommandState::Ended { .. }));
}

#[tokio::test]
async fn commands_are_numbered_from_one_in_each_session() {
    let commands = BackgroundCommandsAdapter::new();

    assert_eq!(start(&commands, "echo a").await, 1);
    assert_eq!(start(&commands, "echo b").await, 2);
    for number in [0, 3] {
        assert!(commands.find(SESSION, number).is_err(), "{number}");
    }
}

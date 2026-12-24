use super::*;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(20);

/// Passes on what the terminals print.
struct Output(Mutex<Sender<String>>);

impl EmitEvent for Output {
    fn execute(&self, event: DomainEvent) {
        if let DomainEvent::TerminalOutput { data, .. } = event {
            let _ = self.0.lock().unwrap().send(data);
        }
    }
}

/// Passes on which shells exited, and how.
struct Exits(Mutex<Sender<(TerminalId, Option<i32>)>>);

impl EmitEvent for Exits {
    fn execute(&self, event: DomainEvent) {
        if let DomainEvent::TerminalExited { terminal_id, code } = event {
            let _ = self.0.lock().unwrap().send((terminal_id, code));
        }
    }
}

fn shells(events: impl EmitEvent + 'static) -> PtyShellsAdapter {
    PtyShellsAdapter::new(PtyShellsAdapterDeps {
        events: Arc::new(events),
    })
}

fn write(shells: &PtyShellsAdapter, id: TerminalId, data: &[u8]) -> TerminalResult<()> {
    WriteShell::execute(shells, WriteShellInput { id, data })
}

/// A program that is over as soon as it starts.
fn exits_at_once() -> CommandBuilder {
    let (shell, flag) = if cfg!(windows) {
        ("cmd.exe", "/c")
    } else {
        ("/bin/sh", "-c")
    };
    let mut command = CommandBuilder::new(shell);
    command.args([flag, "exit 3"]);
    command
}

/// What is printed up to the second time `text` is: what was typed, and then the answer.
fn read_until_echoed(output: &Receiver<String>, text: &str) {
    let started = Instant::now();
    let mut seen = String::new();
    while seen.matches(text).count() < 2 {
        match output.recv_timeout(LIMIT.saturating_sub(started.elapsed())) {
            Ok(data) => seen.push_str(&data),
            Err(_) => panic!("{text} was not echoed: {seen:?}"),
        }
    }
}

#[test]
fn echoes_through_a_real_shell() {
    let (sender, output) = channel();
    let shells = shells(Output(Mutex::new(sender)));
    let id = TerminalId(uuid::Uuid::now_v7());
    let folder = std::env::temp_dir();
    SpawnShell::execute(
        &shells,
        SpawnShellInput {
            id,
            cwd: &folder.to_string_lossy(),
            cols: 120,
            rows: 30,
        },
    )
    .unwrap();

    // Where the cursor is: ConPTY waits to be told, which xterm.js does in the app.
    write(&shells, id, b"\x1b[1;1R").unwrap();
    write(&shells, id, b"echo cyrano-pty-ok\r").unwrap();

    read_until_echoed(&output, "cyrano-pty-ok");
    KillShell::execute(&shells, id).unwrap();
}

#[test]
fn a_shell_that_exits_at_once_reports_it_and_is_not_kept() {
    let (sender, exits) = channel();
    let shells = shells(Exits(Mutex::new(sender)));
    for shell in 0..5 {
        let id = TerminalId(uuid::Uuid::now_v7());
        shells.start(id, exits_at_once(), 80, 24).unwrap();
        // ConPTY waits for this answer, which xterm.js gives in the app.
        let _ = write(&shells, id, b"\x1b[1;1R");
        let exited = exits.recv_timeout(LIMIT);
        assert_eq!(exited, Ok((id, Some(3))), "shell {shell}");
        assert!(!IsShellOpen::execute(&shells, id), "shell {shell}");
    }
}

#[test]
fn a_shell_that_is_not_open_takes_nothing() {
    let (sender, _exits) = channel();
    let shells = shells(Exits(Mutex::new(sender)));
    let id = TerminalId(uuid::Uuid::nil());
    let size = ResizeShellInput {
        id,
        cols: 80,
        rows: 24,
    };

    for refused in [write(&shells, id, b"ls"), ResizeShell::execute(&shells, size)] {
        let error = refused.unwrap_err().to_string();
        assert!(error.contains("the shell has exited"), "{error}");
    }
}

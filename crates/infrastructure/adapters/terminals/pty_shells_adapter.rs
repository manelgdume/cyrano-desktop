//! Pseudo-terminals with `portable-pty` (ConPTY on Windows). Output is streamed to the UI
//! as `DomainEvent::TerminalOutput`.

use super::pty_output::PtyOutput;
use cyrano_domain::entities::TerminalId;
use cyrano_domain::exceptions::{TerminalError, TerminalResult};
use cyrano_domain::ports::{
    EmitEvent, IsShellOpen, KillShell, ResizeShell, ResizeShellInput, SpawnShell, SpawnShellInput,
    WriteShell, WriteShellInput,
};
use cyrano_domain::value_objects::DomainEvent;
use portable_pty::{native_pty_system, Child, ChildKiller, CommandBuilder, MasterPty, PtySize};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

/// What [`PtyShellsAdapter`] needs.
pub struct PtyShellsAdapterDeps {
    pub events: Arc<dyn EmitEvent>,
}

/// The shells that are open, each in its own terminal.
pub struct PtyShellsAdapter {
    deps: PtyShellsAdapterDeps,
    ptys: Arc<Mutex<HashMap<TerminalId, Pty>>>,
}

struct Pty {
    master: Box<dyn MasterPty + Send>,
    writer: Box<dyn Write + Send>,
    killer: Box<dyn ChildKiller + Send + Sync>,
}

impl PtyShellsAdapter {
    pub fn new(deps: PtyShellsAdapterDeps) -> Self {
        Self {
            deps,
            ptys: Arc::default(),
        }
    }

    fn start(&self, id: TerminalId, command: CommandBuilder, cols: u16, rows: u16) -> TerminalResult<()> {
        let pair = native_pty_system()
            .openpty(Self::size(cols, rows))
            .map_err(Self::failure)?;
        let child = pair.slave.spawn_command(command).map_err(Self::failure)?;
        drop(pair.slave);
        let reader = pair.master.try_clone_reader().map_err(Self::failure)?;
        let writer = pair.master.take_writer().map_err(Self::failure)?;
        // Kept before it is followed: a shell can exit at once, and its exit looks for it here.
        self.ptys.lock().unwrap().insert(
            id,
            Pty {
                master: pair.master,
                writer,
                killer: child.clone_killer(),
            },
        );
        self.follow(id, reader, child).inspect_err(|_| {
            let _ = KillShell::execute(self, id);
        })
    }

    /// Streams what the shell writes, and reports when it exits, from threads of their own.
    fn follow(
        &self,
        id: TerminalId,
        reader: Box<dyn Read + Send>,
        mut child: Box<dyn Child + Send + Sync>,
    ) -> TerminalResult<()> {
        let output = self.stream_from_thread(id, reader)?;
        let events = self.deps.events.clone();
        let ptys = self.ptys.clone();
        std::thread::Builder::new()
            .name(format!("pty-exit-{id}"))
            .spawn(move || {
                let status = child.wait().ok();
                // On Windows the output only ends once the terminal is closed, not when the
                // shell exits: closing it here lets the last of it out before the exit is told.
                let pty = ptys.lock().unwrap().remove(&id);
                let closed_by_itself = pty.is_some();
                drop(pty);
                let _ = output.join();
                let code = status
                    .filter(|_| closed_by_itself)
                    .map(|status| status.exit_code() as i32);
                events.execute(DomainEvent::TerminalExited {
                    terminal_id: id,
                    code,
                });
            })
            .map_err(Self::failure)?;
        Ok(())
    }

    fn stream_from_thread(
        &self,
        id: TerminalId,
        reader: Box<dyn Read + Send>,
    ) -> TerminalResult<JoinHandle<()>> {
        let events = self.deps.events.clone();
        std::thread::Builder::new()
            .name(format!("pty-{id}"))
            .spawn(move || {
                PtyOutput::stream(reader, |data| {
                    events.execute(DomainEvent::TerminalOutput {
                        terminal_id: id,
                        data,
                    });
                });
            })
            .map_err(Self::failure)
    }

    /// The user's shell, in `cwd` when that folder still exists.
    fn user_shell(cwd: &str) -> CommandBuilder {
        let mut command = Self::default_shell();
        if Path::new(cwd).is_dir() {
            command.cwd(cwd);
        }
        command.env("TERM", "xterm-256color");
        command.env("COLORTERM", "truecolor");
        command
    }

    #[cfg(windows)]
    fn default_shell() -> CommandBuilder {
        let mut command = CommandBuilder::new("powershell.exe");
        command.arg("-NoLogo");
        command
    }

    #[cfg(not(windows))]
    fn default_shell() -> CommandBuilder {
        let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());
        let mut command = CommandBuilder::new(shell);
        command.arg("-l");
        command
    }

    fn size(cols: u16, rows: u16) -> PtySize {
        PtySize {
            rows,
            cols,
            pixel_width: 0,
            pixel_height: 0,
        }
    }

    fn exited() -> TerminalError {
        Self::failure("the shell has exited")
    }

    fn failure(reason: impl std::fmt::Display) -> TerminalError {
        TerminalError::failed(format!("terminal: {reason}"))
    }
}

impl SpawnShell for PtyShellsAdapter {
    fn execute<'a>(&self, input: SpawnShellInput<'a>) -> TerminalResult<()> {
        self.start(input.id, Self::user_shell(input.cwd), input.cols, input.rows)
    }
}

impl WriteShell for PtyShellsAdapter {
    fn execute<'a>(&self, input: WriteShellInput<'a>) -> TerminalResult<()> {
        let mut ptys = self.ptys.lock().unwrap();
        let pty = ptys.get_mut(&input.id).ok_or_else(Self::exited)?;
        pty.writer.write_all(input.data).map_err(Self::failure)?;
        pty.writer.flush().map_err(Self::failure)
    }
}

impl ResizeShell for PtyShellsAdapter {
    fn execute(&self, input: ResizeShellInput) -> TerminalResult<()> {
        let ptys = self.ptys.lock().unwrap();
        let pty = ptys.get(&input.id).ok_or_else(Self::exited)?;
        pty.master
            .resize(Self::size(input.cols, input.rows))
            .map_err(Self::failure)
    }
}

impl KillShell for PtyShellsAdapter {
    fn execute(&self, id: TerminalId) -> TerminalResult<()> {
        let pty = self.ptys.lock().unwrap().remove(&id);
        if let Some(mut pty) = pty {
            // Not checked: on Windows portable-pty 0.9 gives an error when it works, and closing
            // the terminal hangs the shell up anyway.
            let _ = pty.killer.kill();
        }
        Ok(())
    }
}

impl IsShellOpen for PtyShellsAdapter {
    fn execute(&self, id: TerminalId) -> bool {
        self.ptys.lock().unwrap().contains_key(&id)
    }
}

#[cfg(test)]
#[path = "pty_shells_adapter_tests.rs"]
mod tests;

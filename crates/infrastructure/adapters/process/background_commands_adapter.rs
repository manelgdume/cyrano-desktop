use super::unread_output::UnreadOutput;
use crate::clients::process::ShellProcess;
use async_trait::async_trait;
use cyrano_domain::entities::{CommandOutput, SessionId};
use cyrano_domain::exceptions::{ProcessError, ProcessResult};
use cyrano_domain::ports::{
    ReadCommandOutput, ReadCommandOutputInput, StartCommand, StartCommandInput, StopAllCommands, StopCommand,
    StopCommandInput, StopSessionCommands,
};
use cyrano_domain::value_objects::CommandState;
use futures::future::join;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::sync::watch;
use tokio::time::timeout;

/// Shell commands that go on while the agent works, by session.
#[derive(Default)]
pub struct BackgroundCommandsAdapter {
    commands: Mutex<HashMap<SessionId, Vec<Arc<BackgroundCommand>>>>,
}

struct BackgroundCommand {
    command: String,
    process_id: Option<u32>,
    output: Arc<Mutex<UnreadOutput>>,
    state: watch::Receiver<CommandState>,
}

impl BackgroundCommand {
    /// How long the last output may take once the command has ended.
    const LAST_OUTPUT: Duration = Duration::from_secs(2);

    fn start(input: StartCommandInput<'_>) -> ProcessResult<Self> {
        let mut process = ShellProcess::start(input.command, input.cwd, &[])?;
        let output = Arc::new(Mutex::new(UnreadOutput::default()));
        let (stdout, stderr) = process.take_output();
        let reading = join(
            tokio::spawn(Self::keep(stdout, output.clone())),
            tokio::spawn(Self::keep(stderr, output.clone())),
        );
        let (ended, state) = watch::channel(CommandState::Running);
        let process_id = process.id();
        tokio::spawn(async move {
            let exit_code = process.wait().await.unwrap_or(None);
            let _ = timeout(Self::LAST_OUTPUT, reading).await;
            ended.send_replace(CommandState::Ended { exit_code });
        });
        Ok(Self {
            command: input.command.into(),
            process_id,
            output,
            state,
        })
    }

    async fn keep(mut reader: impl AsyncRead + Unpin, output: Arc<Mutex<UnreadOutput>>) {
        let mut chunk = [0u8; 8192];
        while let Ok(read @ 1..) = reader.read(&mut chunk).await {
            output.lock().unwrap().add(&chunk[..read]);
        }
    }

    /// Until it ends, or for this long.
    async fn wait(&self, limit: Duration) {
        let mut state = self.state.clone();
        let _ = timeout(limit, state.wait_for(|state| *state != CommandState::Running)).await;
    }

    fn kill(&self) {
        if let (CommandState::Running, Some(id)) = (*self.state.borrow(), self.process_id) {
            ShellProcess::kill(id);
        }
    }

    fn read(&self) -> CommandOutput {
        // First: what it printed before it ended is there once it has ended.
        let state = *self.state.borrow();
        let (text, is_cut) = self.output.lock().unwrap().take();
        CommandOutput {
            command: self.command.clone(),
            text,
            is_cut,
            state,
        }
    }
}

impl BackgroundCommandsAdapter {
    /// How long a command that is killed may take to be over.
    const LAST_MOMENTS: Duration = Duration::from_secs(5);

    pub fn new() -> Self {
        Self::default()
    }

    fn find(&self, session_id: SessionId, number: u32) -> ProcessResult<Arc<BackgroundCommand>> {
        let commands = self.commands.lock().unwrap();
        commands
            .get(&session_id)
            .and_then(|commands| commands.get((number as usize).checked_sub(1)?))
            .cloned()
            .ok_or(ProcessError::CommandNotFound(number))
    }
}

#[async_trait]
impl StartCommand for BackgroundCommandsAdapter {
    async fn execute<'a>(&self, input: StartCommandInput<'a>) -> ProcessResult<u32> {
        let command = Arc::new(BackgroundCommand::start(input)?);
        let mut commands = self.commands.lock().unwrap();
        let of_session = commands.entry(input.session_id).or_default();
        of_session.push(command);
        Ok(of_session.len() as u32)
    }
}

#[async_trait]
impl ReadCommandOutput for BackgroundCommandsAdapter {
    async fn execute(&self, input: ReadCommandOutputInput) -> ProcessResult<CommandOutput> {
        let command = self.find(input.session_id, input.number)?;
        command.wait(input.wait).await;
        Ok(command.read())
    }
}

#[async_trait]
impl StopCommand for BackgroundCommandsAdapter {
    async fn execute(&self, input: StopCommandInput) -> ProcessResult<CommandOutput> {
        let command = self.find(input.session_id, input.number)?;
        command.kill();
        command.wait(Self::LAST_MOMENTS).await;
        Ok(command.read())
    }
}

#[async_trait]
impl StopSessionCommands for BackgroundCommandsAdapter {
    async fn execute(&self, session_id: SessionId) {
        let commands = self.commands.lock().unwrap().remove(&session_id);
        for command in commands.unwrap_or_default() {
            command.kill();
            command.wait(Self::LAST_MOMENTS).await;
        }
    }
}

impl StopAllCommands for BackgroundCommandsAdapter {
    fn execute(&self) {
        let commands = std::mem::take(&mut *self.commands.lock().unwrap());
        for command in commands.values().flatten() {
            command.kill();
        }
    }
}

#[cfg(test)]
#[path = "background_commands_adapter_tests.rs"]
mod tests;

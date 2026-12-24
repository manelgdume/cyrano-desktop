use crate::clients::process::ProcessCommand;
use async_trait::async_trait;
use cyrano_domain::entities::ProcessOutput;
use cyrano_domain::exceptions::{ProcessError, ProcessResult};
use cyrano_domain::ports::{RunProcess, RunProcessInput};
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::Command;

/// Commands run by the shell: PowerShell on Windows, `$SHELL -lc` elsewhere.
#[derive(Default)]
pub struct ShellProcessesAdapter;

impl ShellProcessesAdapter {
    /// The most kept of each output.
    const MAX_CAPTURE: usize = 1024 * 1024;

    pub fn new() -> Self {
        Self
    }

    #[cfg(windows)]
    fn shell(command: &str) -> Command {
        let mut shell = ProcessCommand::create("powershell.exe");
        shell.args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", command]);
        shell
    }

    #[cfg(not(windows))]
    fn shell(command: &str) -> Command {
        let program = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".into());
        let mut shell = ProcessCommand::create(&program);
        shell.args(["-lc", command]);
        shell
    }

    /// Reads to the end, so the command never waits for us, and keeps the start.
    async fn read_capped(mut reader: impl AsyncRead + Unpin) -> String {
        let mut captured = Vec::new();
        let mut chunk = [0u8; 8192];
        while let Ok(read @ 1..) = reader.read(&mut chunk).await {
            let room = Self::MAX_CAPTURE - captured.len();
            captured.extend_from_slice(&chunk[..read.min(room)]);
        }
        String::from_utf8_lossy(&captured).into_owned()
    }
}

#[async_trait]
impl RunProcess for ShellProcessesAdapter {
    async fn execute<'a>(&self, input: RunProcessInput<'a>) -> ProcessResult<ProcessOutput> {
        let mut child = Self::shell(input.command)
            .current_dir(input.cwd)
            .envs(
                input
                    .env
                    .iter()
                    .map(|(name, value)| (name.as_str(), value.as_str())),
            )
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|error| ProcessError::failed(format!("could not start the shell: {error}")))?;
        let stdout = tokio::spawn(Self::read_capped(child.stdout.take().expect("piped")));
        let stderr = tokio::spawn(Self::read_capped(child.stderr.take().expect("piped")));

        let timeout = Duration::from_millis(input.timeout_ms);
        let (exit_code, timed_out) = match tokio::time::timeout(timeout, child.wait()).await {
            Ok(status) => (status.map_err(ProcessError::failed)?.code(), false),
            Err(_) => {
                let _ = child.kill().await;
                (None, true)
            }
        };
        Ok(ProcessOutput {
            stdout: stdout.await.unwrap_or_default(),
            stderr: stderr.await.unwrap_or_default(),
            exit_code,
            timed_out,
        })
    }
}

#[cfg(test)]
#[path = "shell_processes_adapter_tests.rs"]
mod tests;

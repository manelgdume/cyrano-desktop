use crate::clients::process::ShellProcess;
use async_trait::async_trait;
use cyrano_domain::entities::ProcessOutput;
use cyrano_domain::exceptions::ProcessResult;
use cyrano_domain::ports::{RunProcess, RunProcessInput};
use futures::future::join;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt};

/// Shell commands that are waited for.
#[derive(Default)]
pub struct ShellProcessesAdapter;

/// The start of what a command prints, as it is read.
type Captured = Arc<Mutex<Vec<u8>>>;

impl ShellProcessesAdapter {
    /// The most kept of each output.
    const MAX_CAPTURE: usize = 1024 * 1024;
    /// How long the output may go on once the command has ended: a program it left running keeps
    /// it open.
    const LAST_OUTPUT: Duration = Duration::from_secs(2);

    pub fn new() -> Self {
        Self
    }

    /// Reads to the end, so the command never waits for us, and keeps the start.
    async fn capture(mut reader: impl AsyncRead + Unpin, captured: Captured) {
        let mut chunk = [0u8; 8192];
        while let Ok(read @ 1..) = reader.read(&mut chunk).await {
            let mut captured = captured.lock().unwrap();
            let room = Self::MAX_CAPTURE - captured.len();
            captured.extend_from_slice(&chunk[..read.min(room)]);
        }
    }

    fn text(captured: &Captured) -> String {
        String::from_utf8_lossy(&captured.lock().unwrap()).into_owned()
    }
}

#[async_trait]
impl RunProcess for ShellProcessesAdapter {
    async fn execute<'a>(&self, input: RunProcessInput<'a>) -> ProcessResult<ProcessOutput> {
        let mut process = ShellProcess::start(input.command, input.cwd, input.env)?;
        let (stdout, stderr) = (Captured::default(), Captured::default());
        let (stdout_pipe, stderr_pipe) = process.take_output();
        let reading = join(
            tokio::spawn(Self::capture(stdout_pipe, stdout.clone())),
            tokio::spawn(Self::capture(stderr_pipe, stderr.clone())),
        );
        let timeout = Duration::from_millis(input.timeout_ms);
        let (exit_code, timed_out) = match tokio::time::timeout(timeout, process.wait()).await {
            Ok(code) => (code?, false),
            Err(_) => {
                drop(process);
                (None, true)
            }
        };
        let _ = tokio::time::timeout(Self::LAST_OUTPUT, reading).await;
        Ok(ProcessOutput {
            stdout: Self::text(&stdout),
            stderr: Self::text(&stderr),
            exit_code,
            timed_out,
        })
    }
}

#[cfg(test)]
#[path = "shell_processes_adapter_tests.rs"]
mod tests;

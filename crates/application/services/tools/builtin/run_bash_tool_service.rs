use async_trait::async_trait;
use cyrano_domain::entities::{ProcessOutput, ToolInvocation, ToolOutcome};
use cyrano_domain::ports::{
    ReadCommandOutput, ReadCommandOutputInput, RunProcess, RunProcessInput, RunTool, StartCommand,
    StartCommandInput,
};
use cyrano_domain::value_objects::ToolArguments;
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

/// What [`RunBashToolService`] needs.
pub struct RunBashToolServiceDeps {
    pub run_process: Arc<dyn RunProcess>,
    pub start_command: Arc<dyn StartCommand>,
    pub read_output: Arc<dyn ReadCommandOutput>,
}

/// `bash`: runs a shell command in the workspace, until it ends or in the background.
pub struct RunBashToolService {
    deps: RunBashToolServiceDeps,
}

const DEFAULT_TIMEOUT_MS: u64 = 120_000;

/// What a background command gets before its first output is read: one that fails at once says so.
const FIRST_OUTPUT: Duration = Duration::from_secs(2);

impl RunBashToolService {
    pub fn new(deps: RunBashToolServiceDeps) -> Self {
        Self { deps }
    }

    /// stdout, then stderr, then a note on a timeout, a failing exit code or a killed command.
    fn report(output: &ProcessOutput, timeout_ms: u64) -> String {
        let mut content = output.stdout.clone();
        if !output.stderr.is_empty() {
            if !content.is_empty() && !content.ends_with('\n') {
                content.push('\n');
            }
            content.push_str(&output.stderr);
        }
        if output.timed_out {
            content.push_str(&format!("\n[timed out after {timeout_ms} ms]"));
        }
        if content.trim().is_empty() {
            content = "(no output)".into();
        }
        match output.exit_code {
            Some(0) => {}
            Some(code) => content.push_str(&format!("\n[exit code {code}]")),
            None if output.timed_out => {}
            None => content.push_str("\n[killed before it ended]"),
        }
        content
    }

    async fn run(
        &self,
        call: ToolInvocation<'_>,
        command: &str,
        timeout: u64,
    ) -> Result<ToolOutcome, String> {
        let output = self
            .deps
            .run_process
            .execute(RunProcessInput {
                command,
                cwd: call.root,
                timeout_ms: timeout,
                env: &[],
            })
            .await
            .map_err(|error| error.to_string())?;
        Ok(ToolOutcome {
            content: Self::report(&output, timeout),
            is_error: output.timed_out || output.exit_code != Some(0),
            meta: json!({ "command": command, "exit_code": output.exit_code, "timed_out": output.timed_out }),
            ends_turn: None,
            images: vec![],
        })
    }

    async fn start(&self, call: ToolInvocation<'_>, command: &str) -> Result<ToolOutcome, String> {
        let session_id = call.session.id;
        let number = self
            .deps
            .start_command
            .execute(StartCommandInput {
                session_id,
                command,
                cwd: call.root,
            })
            .await
            .map_err(|error| error.to_string())?;
        let output = self
            .deps
            .read_output
            .execute(ReadCommandOutputInput {
                session_id,
                number,
                wait: FIRST_OUTPUT,
            })
            .await
            .map_err(|error| error.to_string())?;
        let exit_code = output.exit_code();
        Ok(ToolOutcome {
            content: output.report(number),
            is_error: exit_code.is_some_and(|code| code != 0),
            meta: json!({ "command": command, "exit_code": exit_code, "background": true }),
            ends_turn: None,
            images: vec![],
        })
    }
}

#[async_trait]
impl RunTool for RunBashToolService {
    async fn execute<'a>(&self, call: ToolInvocation<'a>) -> Result<ToolOutcome, String> {
        let args = ToolArguments::new(call.input);
        let command = args.required_str("command")?;
        if args.optional_bool("background") == Some(true) {
            return self.start(call, command).await;
        }
        let timeout = args
            .optional_u64("timeout_ms")
            .unwrap_or(DEFAULT_TIMEOUT_MS)
            .clamp(1_000, 600_000);
        self.run(call, command, timeout).await
    }
}

#[cfg(test)]
#[path = "run_bash_tool_service_tests.rs"]
mod tests;

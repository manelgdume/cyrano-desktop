use async_trait::async_trait;
use cyrano_domain::entities::{ProcessOutput, ToolInvocation, ToolOutcome};
use cyrano_domain::ports::{RunProcess, RunProcessInput, RunTool};
use cyrano_domain::value_objects::ToolArguments;
use serde_json::json;
use std::sync::Arc;

/// What [`RunBashToolService`] needs.
pub struct RunBashToolServiceDeps {
    pub run_process: Arc<dyn RunProcess>,
}

/// `bash`: runs a shell command in the workspace.
pub struct RunBashToolService {
    deps: RunBashToolServiceDeps,
}

const DEFAULT_TIMEOUT_MS: u64 = 120_000;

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
}

#[async_trait]
impl RunTool for RunBashToolService {
    async fn execute<'a>(&self, call: ToolInvocation<'a>) -> Result<ToolOutcome, String> {
        let args = ToolArguments::new(call.input);
        let command = args.required_str("command")?;
        let timeout = args
            .optional_u64("timeout_ms")
            .unwrap_or(DEFAULT_TIMEOUT_MS)
            .clamp(1_000, 600_000);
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
            .map_err(|e| e.to_string())?;
        Ok(ToolOutcome {
            content: Self::report(&output, timeout),
            is_error: output.timed_out || output.exit_code != Some(0),
            meta: json!({ "command": command, "exit_code": output.exit_code, "timed_out": output.timed_out }),
            ends_turn: None,
        })
    }
}

#[cfg(test)]
#[path = "run_bash_tool_service_tests.rs"]
mod tests;

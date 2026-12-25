use async_trait::async_trait;
use cyrano_domain::entities::{ToolInvocation, ToolOutcome};
use cyrano_domain::ports::{ReadCommandOutput, ReadCommandOutputInput, RunTool};
use cyrano_domain::value_objects::ToolArguments;
use serde_json::json;
use std::sync::Arc;
use std::time::Duration;

/// What [`ReadCommandOutputToolService`] needs.
pub struct ReadCommandOutputToolServiceDeps {
    pub read_output: Arc<dyn ReadCommandOutput>,
}

/// `read_command_output`: what a background command printed since it was last read.
pub struct ReadCommandOutputToolService {
    deps: ReadCommandOutputToolServiceDeps,
}

const MAX_WAIT_MS: u64 = 300_000;

impl ReadCommandOutputToolService {
    pub fn new(deps: ReadCommandOutputToolServiceDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl RunTool for ReadCommandOutputToolService {
    async fn execute<'a>(&self, call: ToolInvocation<'a>) -> Result<ToolOutcome, String> {
        let arguments = ToolArguments::new(call.input);
        let number = arguments.required_u32("command_id")?;
        let wait = arguments.optional_u64("wait_ms").unwrap_or(0).min(MAX_WAIT_MS);
        let output = self
            .deps
            .read_output
            .execute(ReadCommandOutputInput {
                session_id: call.session.id,
                number,
                wait: Duration::from_millis(wait),
            })
            .await
            .map_err(|error| error.to_string())?;
        let meta = json!({ "command": output.command, "exit_code": output.exit_code() });
        Ok(ToolOutcome::ok(output.report(number), meta))
    }
}

#[cfg(test)]
#[path = "read_command_output_tool_service_tests.rs"]
mod tests;

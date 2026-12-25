use async_trait::async_trait;
use cyrano_domain::entities::{ToolInvocation, ToolOutcome};
use cyrano_domain::ports::{RunTool, StopCommand, StopCommandInput};
use cyrano_domain::value_objects::ToolArguments;
use serde_json::json;
use std::sync::Arc;

/// What [`StopCommandToolService`] needs.
pub struct StopCommandToolServiceDeps {
    pub stop_command: Arc<dyn StopCommand>,
}

/// `stop_command`: ends a background command.
pub struct StopCommandToolService {
    deps: StopCommandToolServiceDeps,
}

impl StopCommandToolService {
    pub fn new(deps: StopCommandToolServiceDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl RunTool for StopCommandToolService {
    async fn execute<'a>(&self, call: ToolInvocation<'a>) -> Result<ToolOutcome, String> {
        let number = ToolArguments::new(call.input).required_u32("command_id")?;
        let output = self
            .deps
            .stop_command
            .execute(StopCommandInput {
                session_id: call.session.id,
                number,
            })
            .await
            .map_err(|error| error.to_string())?;
        let meta = json!({ "command": output.command });
        Ok(ToolOutcome::ok(output.report(number), meta))
    }
}

#[cfg(test)]
#[path = "stop_command_tool_service_tests.rs"]
mod tests;

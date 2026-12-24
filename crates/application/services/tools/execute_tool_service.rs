#[cfg_attr(test, mockall_double::double)]
use crate::factories::ToolFactory;
use crate::request::{ExecuteToolServiceRequest, ToolFactoryRequest};
use crate::response::ExecuteToolServiceResponse;
use cyrano_domain::entities::{FinishedToolCall, Project, Session, ToolInvocation, ToolOutcome};
use cyrano_domain::ports::{CallExternalTool, RunAfterToolHooks, RunBeforeToolHooks};
use cyrano_domain::value_objects::ToolArguments;
use serde_json::Value;
use std::sync::Arc;

/// Where a tool runs.
#[derive(Debug, Clone, Copy)]
pub struct ToolContext<'a> {
    pub project: &'a Project,
    pub session: &'a Session,
    /// The session's worktree, or the project root.
    pub root: &'a str,
}

/// What the tool executor talks to.
pub struct ExecuteToolServiceDeps {
    /// The built-in tools, one service each.
    pub tools: Arc<ToolFactory>,
    /// Tools of enabled plugins (MCP servers).
    pub external: Arc<dyn CallExternalTool>,
    /// Plugin hooks that may block the call before it runs.
    pub before: Arc<dyn RunBeforeToolHooks>,
    pub after: Arc<dyn RunAfterToolHooks>,
}

/// Runs a tool call: checks the input, runs the plugins' hooks around it, hands it to the
/// built-in tool or the plugin with that name, and caps what goes back to the model.
pub struct ExecuteToolService {
    deps: ExecuteToolServiceDeps,
}

const MAX_OUTPUT: usize = 30_000;

impl ExecuteToolService {
    pub fn new(deps: ExecuteToolServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(&self, request: ExecuteToolServiceRequest<'a>) -> ExecuteToolServiceResponse {
        let ExecuteToolServiceRequest {
            id,
            context,
            name,
            input,
        } = request;
        let call = ToolInvocation {
            id,
            session: context.session,
            root: context.root,
            name,
            input,
        };
        if let Err(reason) = Self::validate_input(input) {
            return Self::respond(ToolOutcome::error(reason));
        }
        if let Err(reason) = self.deps.before.execute(call).await {
            return Self::respond(ToolOutcome::error(reason));
        }
        let outcome = self.run(call).await;
        self.deps
            .after
            .execute(FinishedToolCall {
                call,
                outcome: &outcome,
            })
            .await;
        Self::respond(outcome)
    }
}

impl ExecuteToolService {
    fn respond(outcome: ToolOutcome) -> ExecuteToolServiceResponse {
        ExecuteToolServiceResponse { outcome }
    }

    /// The model must send a JSON object; a reply cut mid-JSON arrives marked as such.
    fn validate_input(input: &Value) -> Result<(), String> {
        if !input.is_object() {
            return Err("Tool input must be a JSON object.".into());
        }
        if let Some(text) = ToolArguments::new(input).invalid_json() {
            return Err(format!("The tool input was not valid JSON: {text}"));
        }
        Ok(())
    }

    /// The built-in tool with that name, or else a plugin's; the output is capped.
    async fn run(&self, call: ToolInvocation<'_>) -> ToolOutcome {
        let result = match self
            .deps
            .tools
            .execute(ToolFactoryRequest { name: call.name })
            .tool
        {
            Some(tool) => tool.execute(call).await,
            None => self.call_external(call).await,
        };
        match result {
            Ok(mut outcome) => {
                outcome.content = Self::truncate(outcome.content, MAX_OUTPUT);
                outcome
            }
            Err(message) => ToolOutcome::error(message),
        }
    }

    /// A tool of an enabled plugin (MCP server).
    async fn call_external(&self, call: ToolInvocation<'_>) -> Result<ToolOutcome, String> {
        self.deps
            .external
            .execute(call)
            .await
            .ok_or_else(|| format!("Unknown tool `{}`.", call.name))
    }

    fn truncate(mut text: String, max: usize) -> String {
        if text.len() > max {
            let mut end = max;
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            text.truncate(end);
            text.push_str("\n… [output truncated]");
        }
        text
    }
}

// Not `automock`: its calls answer at once, and a test may need a tool that takes its time.
#[cfg(test)]
mockall::mock! {
    pub ExecuteToolService {
        pub fn execute<'a>(
            &self,
            request: ExecuteToolServiceRequest<'a>,
        ) -> impl std::future::Future<Output = ExecuteToolServiceResponse> + Send;
    }
}

#[cfg(test)]
#[path = "execute_tool_service_tests.rs"]
mod tests;

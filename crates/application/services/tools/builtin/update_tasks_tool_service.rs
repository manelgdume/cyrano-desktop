use async_trait::async_trait;
use cyrano_domain::entities::{ToolInvocation, ToolOutcome};
use cyrano_domain::ports::RunTool;
use cyrano_domain::value_objects::{AgentTask, AgentTaskStatus};
use serde_json::json;

/// `update_tasks`: shows the user the steps of the work and where it is.
#[derive(Debug, Default, Clone, Copy)]
pub struct UpdateTasksToolService;

impl UpdateTasksToolService {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl RunTool for UpdateTasksToolService {
    async fn execute<'a>(&self, call: ToolInvocation<'a>) -> Result<ToolOutcome, String> {
        let tasks = AgentTask::parse_list(call.input)?;
        let done = tasks
            .iter()
            .filter(|task| task.status == AgentTaskStatus::Done)
            .count();
        let content = format!("The user sees the list: {done} of {} done.", tasks.len());
        Ok(ToolOutcome::ok(content, json!({ "tasks": tasks })))
    }
}

#[cfg(test)]
#[path = "update_tasks_tool_service_tests.rs"]
mod tests;

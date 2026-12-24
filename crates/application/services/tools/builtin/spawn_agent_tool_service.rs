use async_trait::async_trait;
use cyrano_domain::entities::{ToolInvocation, ToolOutcome};
use cyrano_domain::ports::{RunSubagent, RunSubagentInput, RunTool};
use cyrano_domain::value_objects::{AgentMode, AgentRunEnd, SubagentAccess, SubagentReport, SubagentTask};
use serde_json::json;
use std::sync::Arc;

/// What [`SpawnAgentToolService`] needs.
pub struct SpawnAgentToolServiceDeps {
    pub run_subagent: Arc<dyn RunSubagent>,
}

/// `spawn_agent`: a subagent does a task, and its report is the result of the call.
pub struct SpawnAgentToolService {
    deps: SpawnAgentToolServiceDeps,
}

impl SpawnAgentToolService {
    pub fn new(deps: SpawnAgentToolServiceDeps) -> Self {
        Self { deps }
    }

    /// The report for the model; for the card, whether it edited and the tokens it took.
    fn outcome(report: SubagentReport) -> ToolOutcome {
        let SubagentReport {
            end,
            text,
            edited,
            tokens,
        } = report;
        let text = text.unwrap_or_else(|| "It wrote no report.".into());
        let unfinished =
            |why: &str| ToolOutcome::error(format!("The subagent did not finish: {why}\n\n{text}"));
        let outcome = match end {
            AgentRunEnd::Replied | AgentRunEnd::ReadyForReview | AgentRunEnd::PlanPresented => {
                ToolOutcome::ok(text, json!({}))
            }
            AgentRunEnd::StepLimit => unfinished("it took too many steps."),
            AgentRunEnd::OutputLimit => unfinished("its last reply was cut off."),
            AgentRunEnd::Declined { reason } => {
                unfinished(reason.as_deref().unwrap_or("the model declined the task."))
            }
            AgentRunEnd::Failed { message } => unfinished(&message),
            AgentRunEnd::Stopped | AgentRunEnd::Interrupted => {
                ToolOutcome::stopped("Stopped by the user while the subagent worked.")
            }
        };
        ToolOutcome {
            meta: json!({ "edited": edited, "tokens": tokens }),
            ..outcome
        }
    }
}

#[async_trait]
impl RunTool for SpawnAgentToolService {
    async fn execute<'a>(&self, call: ToolInvocation<'a>) -> Result<ToolOutcome, String> {
        let task = SubagentTask::parse(call.input)?;
        if task.access == SubagentAccess::Edit && call.session.agent_mode != AgentMode::Agent {
            return Err(format!(
                "In {} mode nothing changes files, so a subagent can only have `read` access.",
                call.session.agent_mode
            ));
        }
        let input = RunSubagentInput {
            parent: call.session,
            call_id: call.id,
            task,
        };
        self.deps
            .run_subagent
            .execute(input)
            .await
            .map(Self::outcome)
            .map_err(|error| format!("The subagent could not run: {error}"))
    }
}

#[cfg(test)]
#[path = "spawn_agent_tool_service_tests.rs"]
mod tests;

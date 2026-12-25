use async_trait::async_trait;
use cyrano_domain::entities::{ToolInvocation, ToolOutcome};
use cyrano_domain::ports::RunTool;
use cyrano_domain::value_objects::{ToolArguments, TurnEnd};
use serde_json::json;

/// `present_plan` (plan mode): shows the plan to the user, who runs it in agent mode.
#[derive(Debug, Default, Clone, Copy)]
pub struct PresentPlanToolService;

impl PresentPlanToolService {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl RunTool for PresentPlanToolService {
    async fn execute<'a>(&self, call: ToolInvocation<'a>) -> Result<ToolOutcome, String> {
        let plan = ToolArguments::new(call.input).required_str("plan")?;
        Ok(ToolOutcome {
            content: "The plan is shown to the user. Stop here: they review it and run it in agent mode."
                .into(),
            is_error: false,
            meta: json!({ "plan": plan }),
            ends_turn: Some(TurnEnd::PlanPresented),
            images: vec![],
        })
    }
}

#[cfg(test)]
#[path = "present_plan_tool_service_tests.rs"]
mod tests;

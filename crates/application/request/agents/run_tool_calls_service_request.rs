use crate::services::ToolContext;
use cyrano_domain::entities::{AgentRun, Message};

/// What [`RunToolCallsService`](crate::services::RunToolCallsService) takes.
pub struct RunToolCallsServiceRequest<'a> {
    pub run: &'a mut AgentRun,
    pub context: ToolContext<'a>,
    /// The assistant message whose tool calls run.
    pub message: &'a Message,
}

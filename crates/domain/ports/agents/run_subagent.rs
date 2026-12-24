use crate::entities::{Session, ToolCallId};
use crate::value_objects::{SubagentReport, SubagentTask};
use async_trait::async_trait;
use cyrano_shared::errors::DomainError;

#[derive(Debug, Clone, PartialEq)]
pub struct RunSubagentInput<'a> {
    /// The session of the agent that starts it.
    pub parent: &'a Session,
    /// The call that asks for it.
    pub call_id: ToolCallId,
    pub task: SubagentTask,
}

/// Runs a subagent until it ends, however it goes, and gives back its report.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait RunSubagent: Send + Sync {
    async fn execute<'a>(&self, input: RunSubagentInput<'a>) -> Result<SubagentReport, DomainError>;
}

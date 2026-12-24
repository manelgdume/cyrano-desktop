use crate::entities::AgentRunId;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegisterSubagentRunInput {
    pub run_id: AgentRunId,
    /// The run whose agent started it.
    pub parent_run_id: AgentRunId,
}

/// Registers the run of a subagent. It takes no slot, since its parent keeps the one it has while
/// it waits, and it is asked to stop when its parent is.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait RegisterSubagentRun: Send + Sync {
    fn execute(&self, input: RegisterSubagentRunInput);
}

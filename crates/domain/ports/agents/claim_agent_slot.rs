use crate::entities::AgentRunId;
use crate::value_objects::AgentSlotClaim;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClaimAgentSlotInput {
    pub run_id: AgentRunId,
    pub max_parallel: usize,
}

/// Registers a run of an agent: it runs now when fewer than `max_parallel` runs
/// are going and nobody is queued, else it is queued.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait ClaimAgentSlot: Send + Sync {
    fn execute(&self, input: ClaimAgentSlotInput) -> AgentSlotClaim;
}

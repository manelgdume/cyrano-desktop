use crate::entities::AgentRunId;
use async_trait::async_trait;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaitAgentSlotInput {
    pub run_id: AgentRunId,
    pub max_parallel: usize,
}

/// Waits until a queued run is at the head of the queue and a slot is free, then takes the
/// slot. `false` when the run was stopped while waiting (it leaves the queue).
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait WaitAgentSlot: Send + Sync {
    async fn execute(&self, input: WaitAgentSlotInput) -> bool;
}

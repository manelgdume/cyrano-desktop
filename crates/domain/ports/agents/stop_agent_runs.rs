use crate::entities::AgentRunId;
use async_trait::async_trait;

/// Asks runs to stop, all before waiting for any (one that is queued must not take the slot of
/// another), and completes once they have ended. Returns how many were going.
#[cfg_attr(feature = "mocks", mockall::automock)]
#[async_trait]
pub trait StopAgentRuns: Send + Sync {
    async fn execute(&self, run_ids: Vec<AgentRunId>) -> usize;
}

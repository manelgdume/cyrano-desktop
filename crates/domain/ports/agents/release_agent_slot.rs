use crate::entities::AgentRunId;

/// Forgets a run that ended (or never started): frees its slot for the queue and tells whoever
/// waits for it to stop. Called last, once nothing else is left to do for the run.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait ReleaseAgentSlot: Send + Sync {
    fn execute(&self, run_id: AgentRunId);
}

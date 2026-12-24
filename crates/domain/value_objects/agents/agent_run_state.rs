use crate::value_objects::AgentRunEnd;
use serde::{Deserialize, Serialize};

/// Where a run of an agent is.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentRunState {
    /// Waits for a free slot: as many agents as allowed are working.
    Queued,
    Running,
    /// A tool call waits for the user's permission.
    NeedsPermission,
    Ended(AgentRunEnd),
}

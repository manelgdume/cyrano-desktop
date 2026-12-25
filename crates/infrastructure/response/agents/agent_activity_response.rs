use cyrano_domain::value_objects::AgentActivity;
use serde::Serialize;

/// What an agent does while it writes nothing.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(tag = "type", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum AgentActivityResponse {
    Retrying {
        retry: u32,
        retries: u32,
        wait_ms: u32,
        reason: String,
    },
    Compacting,
}

impl From<AgentActivity> for AgentActivityResponse {
    fn from(activity: AgentActivity) -> Self {
        match activity {
            AgentActivity::Retrying {
                retry,
                retries,
                wait_ms,
                reason,
            } => Self::Retrying {
                retry,
                retries,
                wait_ms: crate::response::n32(wait_ms),
                reason,
            },
            AgentActivity::Compacting => Self::Compacting,
        }
    }
}

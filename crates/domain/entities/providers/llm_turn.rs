use crate::entities::BilledCall;
use crate::value_objects::{Block, ProviderState, StopReason, Usage};

/// A finished reply of a language model.
#[derive(Debug, Clone, PartialEq)]
pub struct LlmTurn {
    pub blocks: Vec<Block>,
    pub stop: StopReason,
    /// What the reply itself read and wrote.
    pub usage: Usage,
    /// What the provider bills for it, which may be more than the reply.
    pub calls: Vec<BilledCall>,
    /// The model that actually answered (a fallback model may have taken over).
    pub served_by: Option<String>,
    pub provider_state: Option<ProviderState>,
}

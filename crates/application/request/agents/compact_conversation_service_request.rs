use cyrano_domain::entities::{AgentRunId, Session};
use cyrano_domain::value_objects::ModelRef;

/// What [`CompactConversationService`](crate::services::CompactConversationService) takes.
pub struct CompactConversationServiceRequest<'a> {
    pub run_id: AgentRunId,
    pub session: &'a Session,
    pub model: &'a ModelRef,
    /// Tokens the model reads and writes at most, when it is known.
    pub window: Option<u64>,
}

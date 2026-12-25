use cyrano_domain::entities::{AgentRunId, LlmRequest, SessionId};
use cyrano_domain::value_objects::{ModelRef, ReplyUse};

/// What [`StreamAgentTurnService`](crate::services::StreamAgentTurnService) takes.
pub struct StreamAgentTurnServiceRequest<'a> {
    pub session_id: SessionId,
    /// Whose usage it is: the session the user sees.
    pub billed_session_id: SessionId,
    pub run_id: AgentRunId,
    pub model: &'a ModelRef,
    pub reply_use: ReplyUse,
    pub request: LlmRequest,
}

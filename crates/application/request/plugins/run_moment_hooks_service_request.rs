use crate::request::RunMoment;
use cyrano_domain::entities::{AgentRunId, SessionId};

/// What [`RunMomentHooksService`](crate::services::RunMomentHooksService) takes.
#[derive(Debug, Clone, PartialEq)]
pub struct RunMomentHooksServiceRequest {
    pub run_id: AgentRunId,
    pub session_id: SessionId,
    pub moment: RunMoment,
}

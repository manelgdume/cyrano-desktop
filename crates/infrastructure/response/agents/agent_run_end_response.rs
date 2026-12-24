use cyrano_domain::value_objects::AgentRunEnd;
use serde::Serialize;

/// How a run ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
#[serde(tag = "type", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum AgentRunEndResponse {
    Replied,
    ReadyForReview,
    PlanPresented,
    StepLimit,
    OutputLimit,
    Declined { reason: Option<String> },
    Stopped,
    Interrupted,
    Failed { message: String },
}

impl From<AgentRunEnd> for AgentRunEndResponse {
    fn from(end: AgentRunEnd) -> Self {
        match end {
            AgentRunEnd::Replied => Self::Replied,
            AgentRunEnd::ReadyForReview => Self::ReadyForReview,
            AgentRunEnd::PlanPresented => Self::PlanPresented,
            AgentRunEnd::StepLimit => Self::StepLimit,
            AgentRunEnd::OutputLimit => Self::OutputLimit,
            AgentRunEnd::Declined { reason } => Self::Declined { reason },
            AgentRunEnd::Stopped => Self::Stopped,
            AgentRunEnd::Interrupted => Self::Interrupted,
            AgentRunEnd::Failed { message } => Self::Failed { message },
        }
    }
}

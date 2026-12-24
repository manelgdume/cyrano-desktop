use serde::{Deserialize, Serialize};

/// How a run of an agent ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentRunEnd {
    /// The agent answered and changed no files.
    Replied,
    /// The agent finished and changed files.
    ReadyForReview,
    /// The plan waits for the user.
    PlanPresented,
    /// It made as many model calls as one prompt may.
    StepLimit,
    /// The reply reached the model's output limit.
    OutputLimit,
    /// The model declined the request.
    Declined {
        reason: Option<String>,
    },
    /// The user stopped it.
    Stopped,
    /// The app closed while it was going.
    Interrupted,
    Failed {
        message: String,
    },
}

impl AgentRunEnd {
    /// What hooks know it by.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Replied => "replied",
            Self::ReadyForReview => "ready_for_review",
            Self::PlanPresented => "plan_presented",
            Self::StepLimit => "step_limit",
            Self::OutputLimit => "output_limit",
            Self::Declined { .. } => "declined",
            Self::Stopped => "stopped",
            Self::Interrupted => "interrupted",
            Self::Failed { .. } => "failed",
        }
    }
}

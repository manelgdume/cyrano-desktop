use serde::{Deserialize, Serialize};

/// How a tool call ends the agent's turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TurnEnd {
    /// `present_plan`: the plan waits for the user.
    PlanPresented,
    /// The user stopped the agent.
    Stopped,
}

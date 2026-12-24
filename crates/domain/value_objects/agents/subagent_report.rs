use crate::value_objects::AgentRunEnd;

/// What a subagent gives back to the agent that started it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubagentReport {
    pub end: AgentRunEnd,
    /// Its last reply; `None` when it wrote none.
    pub text: Option<String>,
    /// Whether it changed files, however it ended.
    pub edited: bool,
    /// Tokens of all its requests.
    pub tokens: u64,
}

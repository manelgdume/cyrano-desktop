use crate::value_objects::AgentMode;

/// What a subagent may do with the files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SubagentAccess {
    /// Only reads and searches, so several can work at once and none asks for permission.
    Read,
    /// Also edits and runs commands, in the files of the agent that started it.
    Edit,
}

impl SubagentAccess {
    /// Every value, in declaration order.
    pub const ALL: [Self; 2] = [Self::Read, Self::Edit];

    /// Text the model gives it as.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Edit => "edit",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.as_str() == text)
    }

    /// The mode the subagent works in.
    pub fn agent_mode(self) -> AgentMode {
        match self {
            Self::Read => AgentMode::Ask,
            Self::Edit => AgentMode::Agent,
        }
    }
}

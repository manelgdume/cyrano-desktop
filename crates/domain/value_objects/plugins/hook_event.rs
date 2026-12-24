use serde::{Deserialize, Serialize};
use std::fmt;

/// When a hook plugin runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HookEvent {
    /// The agent starts to work on a prompt.
    RunStarted,
    /// Before a tool call; a failing hook blocks it.
    PreToolUse,
    /// After a tool call that worked.
    PostToolUse,
    /// After a tool call that did not work.
    ToolFailed,
    /// A tool call waits for the user's permission.
    PermissionRequested,
    /// The agent is done with a prompt, unless the user stopped it.
    RunEnded,
}

impl HookEvent {
    /// Every value, in declaration order.
    pub const ALL: [Self; 6] = [
        Self::RunStarted,
        Self::PreToolUse,
        Self::PostToolUse,
        Self::ToolFailed,
        Self::PermissionRequested,
        Self::RunEnded,
    ];

    /// Text it is stored and sent as.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::RunStarted => "run_started",
            Self::PreToolUse => "pre_tool_use",
            Self::PostToolUse => "post_tool_use",
            Self::ToolFailed => "tool_failed",
            Self::PermissionRequested => "permission_requested",
            Self::RunEnded => "run_ended",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.as_str() == text)
    }

    /// Whether it is about one tool call, so its hooks can be only for some.
    pub fn is_about_a_tool(self) -> bool {
        !matches!(self, Self::RunStarted | Self::RunEnded)
    }

    /// Whether a hook that fails stops what was about to happen.
    pub fn can_block(self) -> bool {
        self == Self::PreToolUse
    }
}

impl fmt::Display for HookEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

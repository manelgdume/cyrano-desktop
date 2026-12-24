use serde::{Deserialize, Serialize};
use std::fmt;

/// What a plugin adds: tools (MCP), instructions (skill) or commands around tool calls (hook).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PluginKind {
    Mcp,
    Skill,
    Hook,
}

impl PluginKind {
    /// Every value, in declaration order.
    pub const ALL: [Self; 3] = [Self::Mcp, Self::Skill, Self::Hook];

    /// Text it is stored and sent as.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Mcp => "mcp",
            Self::Skill => "skill",
            Self::Hook => "hook",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|value| value.as_str() == text)
    }
}

impl fmt::Display for PluginKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

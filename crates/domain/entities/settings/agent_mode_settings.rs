use serde::{Deserialize, Serialize};

/// What the user changed in one agent mode (Settings › Agents).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AgentModeSettings {
    /// The user's prompt, with `{{variables}}`; `None` uses the mode's default.
    pub prompt: Option<String>,
}

impl AgentModeSettings {
    /// Longest prompt accepted, in characters.
    pub const MAX_PROMPT: usize = 100_000;
}

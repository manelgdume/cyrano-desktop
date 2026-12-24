use serde::{Deserialize, Serialize};

/// When the agents have the instructions of a skill in front of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkillUse {
    /// They only know what it is for, and read it when they need it.
    #[default]
    WhenRelevant,
    /// In every prompt, whole.
    Always,
}

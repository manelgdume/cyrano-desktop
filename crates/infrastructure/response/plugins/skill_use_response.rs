use cyrano_domain::value_objects::SkillUse;
use serde::Serialize;

/// When the agents have a skill in front of them.
#[derive(Debug, Clone, Copy, Serialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum SkillUseResponse {
    WhenRelevant,
    Always,
}

impl From<SkillUse> for SkillUseResponse {
    fn from(value: SkillUse) -> Self {
        match value {
            SkillUse::WhenRelevant => Self::WhenRelevant,
            SkillUse::Always => Self::Always,
        }
    }
}

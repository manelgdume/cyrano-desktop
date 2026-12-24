use cyrano_domain::value_objects::SkillUse;
use serde::Deserialize;

/// When the agents have a skill in front of them.
#[derive(Debug, Clone, Copy, Deserialize, specta::Type)]
#[serde(rename_all = "snake_case")]
pub enum SkillUseRequest {
    WhenRelevant,
    Always,
}

impl From<SkillUseRequest> for SkillUse {
    fn from(value: SkillUseRequest) -> Self {
        match value {
            SkillUseRequest::WhenRelevant => Self::WhenRelevant,
            SkillUseRequest::Always => Self::Always,
        }
    }
}

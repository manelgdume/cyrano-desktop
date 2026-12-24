use crate::response::PluginCategoryResponse;
use cyrano_domain::entities::SuggestedSkill;
use serde::Serialize;

/// A skill of a public repository, to install from its source.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SuggestedSkillResponse {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: PluginCategoryResponse,
    /// The page of its folder.
    pub source: String,
    pub path: String,
}

impl From<SuggestedSkill> for SuggestedSkillResponse {
    fn from(skill: SuggestedSkill) -> Self {
        Self {
            id: skill.id,
            name: skill.name,
            description: skill.description,
            category: skill.category.into(),
            source: skill.source,
            path: skill.path,
        }
    }
}

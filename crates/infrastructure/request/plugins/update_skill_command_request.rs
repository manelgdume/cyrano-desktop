use crate::request::SkillUseRequest;

/// Input of [`update_skill_command`](crate::commands::plugins::update_skill_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateSkillCommandRequest {
    pub plugin_id: String,
    pub name: String,
    pub description: String,
    pub content: String,
    pub applies: SkillUseRequest,
}

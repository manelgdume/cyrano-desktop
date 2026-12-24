/// What [`ReadSkillTextService`](crate::services::ReadSkillTextService) gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadSkillTextServiceResponse {
    pub name: String,
    /// When to use it. Never empty unless the skill is.
    pub description: String,
    pub content: String,
}

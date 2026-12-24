/// Input of [`find_skills_command`](crate::commands::plugins::find_skills_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct FindSkillsCommandRequest {
    /// A folder, a GitHub repository or a git address.
    pub source: String,
}

/// Input of [`install_skills_command`](crate::commands::plugins::install_skills_command).
#[derive(Debug, Clone, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct InstallSkillsCommandRequest {
    /// A folder, a GitHub repository or a git address.
    pub source: String,
    /// The folders of the ones to install, in the source.
    pub paths: Vec<String>,
}

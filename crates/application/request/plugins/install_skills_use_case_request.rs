/// What [`InstallSkillsUseCase`](crate::use_cases::plugins::InstallSkillsUseCase) takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallSkillsUseCaseRequest {
    /// A folder, a GitHub repository or a git address, as the user wrote it.
    pub source: String,
    /// The folders of those to install, from the root of the source.
    pub paths: Vec<String>,
}

/// What [`FindSkillsUseCase`](crate::use_cases::plugins::FindSkillsUseCase) takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindSkillsUseCaseRequest {
    /// A folder, a GitHub repository or a git address, as the user wrote it.
    pub source: String,
}

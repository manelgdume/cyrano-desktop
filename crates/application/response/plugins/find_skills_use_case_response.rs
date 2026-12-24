use cyrano_domain::entities::SkillPackage;

/// A skill of a source, and the `source` its plugin would have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundSkill {
    pub id: String,
    pub package: SkillPackage,
}

/// What [`FindSkillsUseCase`](crate::use_cases::plugins::FindSkillsUseCase) gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindSkillsUseCaseResponse {
    /// By folder.
    pub skills: Vec<FoundSkill>,
}

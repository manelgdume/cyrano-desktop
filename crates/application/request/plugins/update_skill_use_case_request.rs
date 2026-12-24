use cyrano_domain::entities::PluginId;
use cyrano_domain::value_objects::SkillUse;

/// What [`UpdateSkillUseCase`](crate::use_cases::plugins::UpdateSkillUseCase) takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateSkillUseCaseRequest {
    pub id: PluginId,
    pub name: String,
    pub description: String,
    pub content: String,
    pub applies: SkillUse,
}

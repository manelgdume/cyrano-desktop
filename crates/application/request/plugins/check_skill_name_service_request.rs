use cyrano_domain::entities::PluginId;

/// What [`CheckSkillNameService`](crate::services::CheckSkillNameService) takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckSkillNameServiceRequest<'a> {
    pub name: &'a str,
    /// The skill that is to have it, which can have it already.
    pub id: PluginId,
}

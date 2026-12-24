/// What [`ReadSkillTextService`](crate::services::ReadSkillTextService) takes.
#[derive(Debug, Clone, Copy)]
pub struct ReadSkillTextServiceRequest<'a> {
    /// What the `SKILL.md` has.
    pub text: &'a str,
    /// The name of its folder, for one that does not say its own.
    pub folder: &'a str,
}

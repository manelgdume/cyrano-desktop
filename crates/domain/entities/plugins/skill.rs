use crate::entities::PluginId;
use crate::value_objects::SkillUse;

/// Instructions for some kind of work, from a skill plugin that is on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skill {
    pub id: PluginId,
    pub name: String,
    /// When to use it.
    pub description: String,
    pub content: String,
    pub applies: SkillUse,
    /// Paths of the files that come with it.
    pub files: Vec<String>,
}

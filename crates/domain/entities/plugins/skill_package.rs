use crate::entities::SkillFile;

/// A skill as it is found: a folder with a `SKILL.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillPackage {
    /// Its folder, from the root of where it was found; empty when it is the root itself.
    pub path: String,
    pub name: String,
    /// When to use it.
    pub description: String,
    pub content: String,
    /// Those in its folder, without the `SKILL.md`.
    pub files: Vec<SkillFile>,
}

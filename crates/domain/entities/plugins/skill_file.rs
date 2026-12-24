/// A file that comes with a skill: a script, a template, more to read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillFile {
    /// From the folder of the skill, with `/`.
    pub path: String,
    pub bytes: Vec<u8>,
}

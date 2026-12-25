/// What a project tells the agents that work in it, from a file of its own such as `AGENTS.md`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstructionsFile {
    pub name: String,
    pub content: String,
}

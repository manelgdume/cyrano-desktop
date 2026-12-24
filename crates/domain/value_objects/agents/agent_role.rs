/// Whom an agent works for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AgentRole {
    /// The user: it is the agent of a session they see.
    Main,
    /// Another agent, which gave it a task and reads its report.
    Subagent,
}

impl AgentRole {
    /// What the prompt of its mode does not say.
    pub fn prompt_instructions(self) -> Option<&'static str> {
        match self {
            Self::Main => None,
            Self::Subagent => Some(
                "## You are a subagent\n\
                 Another agent gave you the task below, and your last reply is all it gets back. Do \
                 that task and nothing else, with the tools you have, whatever the instructions above \
                 say about others. Nobody can answer you: if something is missing, decide what is \
                 reasonable and say so. End with a short report: what you found or changed, with the \
                 files and lines, and what you could not do or check.",
            ),
        }
    }
}

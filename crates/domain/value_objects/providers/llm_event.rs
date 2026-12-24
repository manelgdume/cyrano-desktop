/// Pieces of a reply while it streams.
#[derive(Debug, Clone, PartialEq)]
pub enum LlmEvent {
    TextDelta(String),
    ThinkingDelta(String),
    /// The model started a tool call; its input arrives with the finished turn.
    ToolUseStarted {
        id: String,
        name: String,
    },
}

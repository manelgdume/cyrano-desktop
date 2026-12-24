/// Why the model ended its reply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StopReason {
    EndTurn,
    ToolUse,
    MaxTokens,
    /// A safety classifier declined; the text says why when the provider gives a reason.
    Refusal(Option<String>),
    Other(String),
}

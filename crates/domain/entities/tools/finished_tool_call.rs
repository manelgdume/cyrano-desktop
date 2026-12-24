use crate::entities::{ToolInvocation, ToolOutcome};

/// A finished tool call and what it returned.
#[derive(Debug, Clone, Copy)]
pub struct FinishedToolCall<'a> {
    pub call: ToolInvocation<'a>,
    pub outcome: &'a ToolOutcome,
}

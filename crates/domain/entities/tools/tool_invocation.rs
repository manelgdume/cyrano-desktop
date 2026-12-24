use crate::entities::{Session, ToolCallId};
use serde_json::Value;

/// One tool call, as hooks and external tools see it.
#[derive(Debug, Clone, Copy)]
pub struct ToolInvocation<'a> {
    pub id: ToolCallId,
    pub session: &'a Session,
    /// The session's worktree, or the project root.
    pub root: &'a str,
    pub name: &'a str,
    pub input: &'a Value,
}

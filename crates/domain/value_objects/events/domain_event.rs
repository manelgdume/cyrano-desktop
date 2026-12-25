use crate::entities::{
    AgentRun, Message, PermissionRequest, PermissionRequestId, ProjectId, Session, SessionId, TerminalId,
    ToolCall,
};
use crate::value_objects::{AgentActivity, DeltaKind};
use serde::{Deserialize, Serialize};

/// Something that happened and the UI should know about. Emitted through the
/// [`crate::ports::EmitEvent`] port.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DomainEvent {
    /// Title, model, worktree… of a session changed.
    SessionUpdated(Session),
    /// A run started, waits for something, ended or used more context.
    AgentRunUpdated(AgentRun),
    /// A piece of the assistant's reply while it streams.
    AssistantDelta {
        session_id: SessionId,
        kind: DeltaKind,
        text: String,
    },
    /// The agent does something other than writing, until it writes again or its run ends.
    AgentActivityChanged {
        session_id: SessionId,
        activity: AgentActivity,
    },
    /// A message was stored (the streamed reply is complete, or tool results came back).
    MessageAdded(Message),
    ToolCallUpdated(ToolCall),
    PermissionRequested(PermissionRequest),
    PermissionResolved {
        session_id: SessionId,
        request_id: PermissionRequestId,
    },
    /// Files changed in a project or one of its worktrees.
    ChangesUpdated {
        project_id: ProjectId,
        session_id: Option<SessionId>,
    },
    /// Output of a terminal (UTF-8, possibly with ANSI escapes).
    TerminalOutput {
        terminal_id: TerminalId,
        data: String,
    },
    TerminalExited {
        terminal_id: TerminalId,
        code: Option<i32>,
    },
    /// Plugins were installed, removed, toggled, or an MCP server (dis)connected.
    PluginsUpdated,
}

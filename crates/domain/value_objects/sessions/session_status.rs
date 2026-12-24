use std::fmt;

/// What a session is doing or waits for. It is not stored: its last run says it
/// ([`AgentRun::status`](crate::entities::AgentRun::status)).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SessionStatus {
    /// Created, no prompt sent yet ("Not started").
    New,
    /// Waiting for a free slot (max parallel agents reached).
    Queued,
    /// The agent is working.
    Running,
    /// The agent finished its turn and waits for the user ("Waiting for you").
    WaitingUser,
    /// A tool call needs approval ("Needs permission").
    NeedsPermission,
    /// The agent considers the task complete ("Ready for review").
    Done,
    /// Stopped by the user or by an error.
    Stopped,
}

impl fmt::Display for SessionStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::New => "new",
            Self::Queued => "queued",
            Self::Running => "running",
            Self::WaitingUser => "waiting for the user",
            Self::NeedsPermission => "waiting for permission",
            Self::Done => "done",
            Self::Stopped => "stopped",
        })
    }
}

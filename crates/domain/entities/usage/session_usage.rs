use crate::entities::{SessionId, UsageTotal};

/// What a session has used, its subagents included.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionUsage {
    /// `None` for all the deleted ones together.
    pub session: Option<UsedSession>,
    pub total: UsageTotal,
}

/// A session that has used something and is still there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsedSession {
    pub id: SessionId,
    pub title: String,
    pub project: String,
}

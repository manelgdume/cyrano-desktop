use crate::entities::{SessionId, UsageEntryId};
use crate::value_objects::{ModelRef, Usage, UsageCharge};
use time::OffsetDateTime;

/// A call to a model in the usage ledger. It is written once, with its cost as it was then, and
/// stays when its session is rewound or deleted: the money was spent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageEntry {
    pub id: UsageEntryId,
    pub created_at: OffsetDateTime,
    /// The session the user sees: what a subagent spends goes to its parent.
    pub session_id: SessionId,
    pub model: ModelRef,
    pub usage: Usage,
    pub charge: UsageCharge,
}

/// How the summarizing of a conversation ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompactionEnd {
    /// The conversation goes on from its summary.
    Compacted,
    /// The user stopped the agent meanwhile.
    Stopped,
}

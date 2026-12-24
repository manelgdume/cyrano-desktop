/// Whether a tool call may run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Authorization {
    Allowed,
    /// Why not, for the model.
    Denied(String),
    /// The user stopped the agent instead of answering.
    Stopped,
}

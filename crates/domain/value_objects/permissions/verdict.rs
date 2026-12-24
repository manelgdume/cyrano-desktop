/// Outcome of the permission policy for one tool call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    Allow,
    Ask,
    /// Refused, with the reason given to the model.
    Deny(String),
}

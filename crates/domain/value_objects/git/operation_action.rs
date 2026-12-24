/// How to end an operation that stopped half way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperationAction {
    /// Go on, with the conflicts resolved and staged.
    Continue,
    /// Put everything back as it was before.
    Abort,
}

use crate::entities::Terminal;

/// A terminal and whether its shell is running.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TerminalState {
    pub terminal: Terminal,
    pub is_open: bool,
}

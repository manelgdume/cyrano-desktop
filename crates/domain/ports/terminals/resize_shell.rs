use crate::entities::TerminalId;
use crate::exceptions::TerminalResult;

#[derive(Debug, Clone, Copy)]
pub struct ResizeShellInput {
    pub id: TerminalId,
    pub cols: u16,
    pub rows: u16,
}

/// Resizes a terminal.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait ResizeShell: Send + Sync {
    fn execute(&self, input: ResizeShellInput) -> TerminalResult<()>;
}

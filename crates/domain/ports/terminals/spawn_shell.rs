use crate::entities::TerminalId;
use crate::exceptions::TerminalResult;

#[derive(Debug, Clone, Copy)]
pub struct SpawnShellInput<'a> {
    pub id: TerminalId,
    pub cwd: &'a str,
    pub cols: u16,
    pub rows: u16,
}

/// Starts a pseudo-terminal for a terminal. Output and exit arrive as
/// `DomainEvent::TerminalOutput` / `TerminalExited` through the adapter's event sink.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait SpawnShell: Send + Sync {
    fn execute<'a>(&self, input: SpawnShellInput<'a>) -> TerminalResult<()>;
}

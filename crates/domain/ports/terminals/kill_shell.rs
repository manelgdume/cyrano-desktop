use crate::entities::TerminalId;
use crate::exceptions::TerminalResult;

/// Kills a terminal's shell.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait KillShell: Send + Sync {
    fn execute(&self, id: TerminalId) -> TerminalResult<()>;
}

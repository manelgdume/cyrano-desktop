use crate::entities::TerminalId;
use crate::exceptions::TerminalResult;

#[derive(Debug, Clone, Copy)]
pub struct WriteShellInput<'a> {
    pub id: TerminalId,
    pub data: &'a [u8],
}

/// Sends input to a terminal's shell.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait WriteShell: Send + Sync {
    fn execute<'a>(&self, input: WriteShellInput<'a>) -> TerminalResult<()>;
}

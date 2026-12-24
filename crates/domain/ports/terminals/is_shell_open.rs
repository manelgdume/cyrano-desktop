use crate::entities::TerminalId;

/// Whether a terminal's shell is running.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait IsShellOpen: Send + Sync {
    fn execute(&self, id: TerminalId) -> bool;
}

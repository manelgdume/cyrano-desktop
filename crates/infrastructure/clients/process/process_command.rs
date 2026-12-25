//! How every program is started.

use tokio::process::Command;

pub(crate) struct ProcessCommand;

impl ProcessCommand {
    /// Windows' `CREATE_NO_WINDOW`: no console window flashes up.
    #[cfg(windows)]
    pub(super) const NO_WINDOW: u32 = 0x0800_0000;

    /// Runs without a window of its own, and not beyond whoever waits for it.
    pub(crate) fn create(program: &str) -> Command {
        let mut command = Command::new(program);
        command.kill_on_drop(true);
        #[cfg(windows)]
        command.creation_flags(Self::NO_WINDOW);
        command
    }
}

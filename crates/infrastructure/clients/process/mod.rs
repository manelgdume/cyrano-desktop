//! Other programs.

mod command_line;
mod process_command;
mod shell_process;

pub(crate) use command_line::{CommandLine, CommandOutput};
pub(crate) use process_command::ProcessCommand;
pub(crate) use shell_process::ShellProcess;

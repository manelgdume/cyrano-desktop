//! Terminals: a shell in the project folder (or an agent's worktree), shown as a tab.

mod close_terminal_use_case;
mod list_terminals_use_case;
mod open_terminal_use_case;
mod reopen_terminal_use_case;
mod resize_terminal_use_case;
mod write_terminal_use_case;

pub use close_terminal_use_case::*;
pub use list_terminals_use_case::*;
pub use open_terminal_use_case::*;
pub use reopen_terminal_use_case::*;
pub use resize_terminal_use_case::*;
pub use write_terminal_use_case::*;

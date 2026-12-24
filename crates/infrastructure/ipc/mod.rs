//! The IPC surface as a whole: the error sent to the UI, and the specta builder that registers
//! every command and event.

pub mod ipc_error;
pub mod specta_builder;

pub use ipc_error::*;
pub use specta_builder::*;

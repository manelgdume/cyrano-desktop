//! Output of the app towards the UI, by feature: each command's own response
//! (`xxxx_command_response`, only when it returns data), each Tauri event (`xxxx_event_response`,
//! one per domain event, emitted by `adapters::system::TauriEventsAdapter`), and the output types they
//! share (`xxxx_response`).

pub mod agents;
pub mod git;
pub mod permissions;
pub mod plugins;
pub mod projects;
pub mod providers;
pub mod response_formatting;
pub mod sessions;
pub mod settings;
pub mod system;
pub mod terminals;
pub mod usage;

pub use agents::*;
pub use git::*;
pub use permissions::*;
pub use plugins::*;
pub use projects::*;
pub use providers::*;
pub use response_formatting::*;
pub use sessions::*;
pub use settings::*;
pub use system::*;
pub use terminals::*;
pub use usage::*;

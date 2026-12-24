//! Input of the UI towards the app, by feature: each command's own request (`xxxx_command_request`), only
//! when it takes data, and the input types they share (`xxxx_request`).

pub mod agents;
pub mod git;
pub mod permissions;
pub mod plugins;
pub mod projects;
pub mod providers;
pub mod request_parsing;
pub mod sessions;
pub mod settings;
pub mod terminals;
pub mod usage;

pub use agents::*;
pub use git::*;
pub use permissions::*;
pub use plugins::*;
pub use projects::*;
pub use providers::*;
pub use request_parsing::*;
pub use sessions::*;
pub use settings::*;
pub use terminals::*;
pub use usage::*;

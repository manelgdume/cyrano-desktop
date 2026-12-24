//! Domain exceptions, one enum per domain. Each converts into the root
//! `cyrano_shared::errors::DomainError`, so `?` carries it up through every layer.

pub mod agents;
pub mod git;
pub mod permissions;
pub mod plugins;
pub mod process;
pub mod projects;
pub mod providers;
pub mod secrets;
pub mod sessions;
pub mod settings;
pub mod storage;
pub mod terminals;
pub mod workspace;

pub use agents::*;
pub use git::*;
pub use permissions::*;
pub use plugins::*;
pub use process::*;
pub use projects::*;
pub use providers::*;
pub use secrets::*;
pub use sessions::*;
pub use settings::*;
pub use storage::*;
pub use terminals::*;
pub use workspace::*;

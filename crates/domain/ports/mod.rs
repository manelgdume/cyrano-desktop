//! Ports: one trait per action, with one input and one output, grouped by domain.
//! Implemented by `infrastructure::adapters` (and, for plugin tools and hooks, by
//! `application` services). Persistence lives in [`crate::repositories`].

pub mod agents;
pub mod git;
pub mod permissions;
pub mod plugins;
pub mod process;
pub mod providers;
pub mod system;
pub mod terminals;
pub mod tools;
pub mod usage;
pub mod workspace;

pub use agents::*;
pub use git::*;
pub use permissions::*;
pub use plugins::*;
pub use process::*;
pub use providers::*;
pub use system::*;
pub use terminals::*;
pub use tools::*;
pub use usage::*;
pub use workspace::*;

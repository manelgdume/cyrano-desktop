//! Services: logic shared by several use cases, grouped by domain. Each is one `…Service` struct
//! with `new(…ServiceDeps)` + `execute(…ServiceRequest) -> …ServiceResponse`. Services that
//! implement a domain port keep that port's `execute` signature.

pub mod agents;
pub mod git;
pub mod plugins;
pub mod projects;
pub mod providers;
pub mod sessions;
pub mod tools;
pub mod usage;

pub use agents::*;
pub use git::*;
pub use plugins::*;
pub use projects::*;
pub use providers::*;
pub use sessions::*;
pub use tools::*;
pub use usage::*;

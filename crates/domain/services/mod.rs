//! Pure domain services: core logic over entities and values.
//!
//! Each service is a struct with a constructor (`new`) and a single `execute`, taking one input
//! (its `…ServiceRequest` from `crate::request`, when it takes anything) and returning one output
//! (its `…ServiceResponse` from `crate::response`, when it gives anything back).
//!
//! Rule: nothing in this module may import `crate::ports` (repositories or external services).
//! Orchestration that needs ports belongs in `application::services`.

pub mod agents;
pub mod git;
pub mod permissions;
pub mod plugins;
pub mod projects;
pub mod providers;
pub mod sessions;
pub mod workspace;

pub use agents::*;
pub use git::*;
pub use permissions::*;
pub use plugins::*;
pub use projects::*;
pub use providers::*;
pub use sessions::*;
pub use workspace::*;

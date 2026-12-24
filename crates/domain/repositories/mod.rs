//! What the app keeps and gives back by its key: one repository per entity, by domain.
//! Implemented in `infrastructure::repositories`.
//!
//! They all speak with the same verbs: `save` (create or update), `create` (what never changes
//! afterwards), `get` / `get_by_x` (one), `list` / `list_by_x` (several) and `delete` /
//! `delete_by_x`. `sum_by_x` adds up what is kept, one total for each X.

pub mod agents;
pub mod permissions;
pub mod plugins;
pub mod projects;
pub mod providers;
pub mod secrets;
pub mod sessions;
pub mod settings;
pub mod terminals;
pub mod usage;

pub use agents::*;
pub use permissions::*;
pub use plugins::*;
pub use projects::*;
pub use providers::*;
pub use secrets::*;
pub use sessions::*;
pub use settings::*;
pub use terminals::*;
pub use usage::*;

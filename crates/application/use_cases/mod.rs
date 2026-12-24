//! Use cases: one `…UseCase` struct per user action, with `new(…UseCaseDeps)` and
//! `execute(…UseCaseRequest) -> …UseCaseResponse` (request and response only when there is data).

pub mod agents;
pub mod git;
pub mod permissions;
pub mod plugins;
pub mod projects;
pub mod providers;
pub mod sessions;
pub mod settings;
pub mod system;
pub mod terminals;
pub mod usage;

//! # Cyrano infrastructure
//!
//! - [`adapters`]: what the app does outside itself, behind `cyrano_domain::ports`. One per
//!   resource, named after its technology (`GitBranchesAdapter`, `PtyShellsAdapter`).
//! - [`repositories`]: what the app keeps, behind `cyrano_domain::repositories`.
//! - [`clients`]: what talks to each technology (SQLite, git, HTTP APIs…) for both. They know
//!   no ports, and turn failures into the errors of the domain.
//! - The app's input/output towards the UI (Tauri IPC), with no business logic:
//!   - [`commands`]: one Tauri command per use case (`xxxx_command`).
//!   - [`request`]: what the UI sends (`xxxx_command_request`, shared `xxxx_request`).
//!   - [`response`]: what the UI receives: `xxxx_command_response`, the Tauri events
//!     (`xxxx_event_response`, one per domain event) and shared `xxxx_response`.
//!   - [`ipc`]: the error sent to the UI and the specta builder that registers everything.

pub mod adapters;
pub mod clients;
pub mod commands;
pub mod ipc;
pub mod repositories;
pub mod request;
pub mod response;

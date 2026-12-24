//! Input of the UI towards the app: one `#[tauri::command]` per use case, one per file, by
//! feature (`xxxx_command`). Each takes its own [`crate::request`] and returns its own
//! [`crate::response`] when it carries data. No business logic: request → use case → response.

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

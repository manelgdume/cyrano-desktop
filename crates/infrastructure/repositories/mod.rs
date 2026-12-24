//! Implementations of `cyrano_domain::repositories`, in the same folders. The name of each
//! says where it keeps things: `Sqlite…`, `File…`, `Keyring…` or `InMemory…` (while the app
//! runs).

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

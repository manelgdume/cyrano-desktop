//! Tauri commands of this feature: one per file.

mod create_custom_endpoint_command;
mod delete_custom_endpoint_command;
mod delete_provider_key_command;
mod list_models_command;
mod list_providers_command;
mod save_provider_key_command;
mod scan_local_servers_command;
mod test_provider_command;

pub use create_custom_endpoint_command::*;
pub use delete_custom_endpoint_command::*;
pub use delete_provider_key_command::*;
pub use list_models_command::*;
pub use list_providers_command::*;
pub use save_provider_key_command::*;
pub use scan_local_servers_command::*;
pub use test_provider_command::*;

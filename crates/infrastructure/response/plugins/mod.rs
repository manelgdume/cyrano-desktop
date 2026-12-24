//! Outputs of this feature, one per file.

pub mod catalog_entry_response;
pub mod catalog_input_response;
pub mod find_skills_command_response;
pub mod found_skill_response;
pub mod hook_event_response;
pub mod install_plugin_command_response;
pub mod list_catalog_command_response;
pub mod list_plugins_command_response;
pub mod mcp_server_response;
pub mod mcp_transport_response;
pub mod plugin_category_response;
pub mod plugin_response;
pub mod plugin_spec_response;
pub mod plugins_updated_event_response;
pub mod search_registry_command_response;
pub mod skill_use_response;
pub mod suggested_skill_response;

pub use catalog_entry_response::*;
pub use catalog_input_response::*;
pub use find_skills_command_response::*;
pub use found_skill_response::*;
pub use hook_event_response::*;
pub use install_plugin_command_response::*;
pub use list_catalog_command_response::*;
pub use list_plugins_command_response::*;
pub use mcp_server_response::*;
pub use mcp_transport_response::*;
pub use plugin_category_response::*;
pub use plugin_response::*;
pub use plugin_spec_response::*;
pub use plugins_updated_event_response::*;
pub use search_registry_command_response::*;
pub use skill_use_response::*;
pub use suggested_skill_response::*;

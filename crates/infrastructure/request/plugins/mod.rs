//! Inputs of this feature, one per file.

pub mod find_skills_command_request;
pub mod hook_event_request;
pub mod install_plugin_command_request;
pub mod install_skills_command_request;
pub mod mcp_transport_request;
pub mod plugin_spec_request;
pub mod restart_plugin_command_request;
pub mod search_registry_command_request;
pub mod secret_value_request;
pub mod skill_use_request;
pub mod toggle_plugin_command_request;
pub mod uninstall_plugin_command_request;
pub mod update_skill_command_request;

pub use find_skills_command_request::*;
pub use hook_event_request::*;
pub use install_plugin_command_request::*;
pub use install_skills_command_request::*;
pub use mcp_transport_request::*;
pub use plugin_spec_request::*;
pub use restart_plugin_command_request::*;
pub use search_registry_command_request::*;
pub use secret_value_request::*;
pub use skill_use_request::*;
pub use toggle_plugin_command_request::*;
pub use uninstall_plugin_command_request::*;
pub use update_skill_command_request::*;

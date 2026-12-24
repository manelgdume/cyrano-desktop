//! Tauri commands of this feature: one per file.

mod find_skills_command;
mod install_plugin_command;
mod install_skills_command;
mod list_catalog_command;
mod list_plugins_command;
mod restart_plugin_command;
mod search_registry_command;
mod toggle_plugin_command;
mod uninstall_plugin_command;
mod update_skill_command;

pub use find_skills_command::*;
pub use install_plugin_command::*;
pub use install_skills_command::*;
pub use list_catalog_command::*;
pub use list_plugins_command::*;
pub use restart_plugin_command::*;
pub use search_registry_command::*;
pub use toggle_plugin_command::*;
pub use uninstall_plugin_command::*;
pub use update_skill_command::*;

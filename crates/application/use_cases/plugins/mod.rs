//! The Plugins page.
mod find_skills_use_case;
mod install_plugin_use_case;
mod install_skills_use_case;
mod list_catalog_use_case;
mod list_plugins_use_case;
mod restart_plugin_use_case;
mod search_registry_use_case;
mod toggle_plugin_use_case;
mod uninstall_plugin_use_case;
mod update_skill_use_case;

pub use find_skills_use_case::*;
pub use install_plugin_use_case::*;
pub use install_skills_use_case::*;
pub use list_catalog_use_case::*;
pub use list_plugins_use_case::*;
pub use restart_plugin_use_case::*;
pub use search_registry_use_case::*;
pub use toggle_plugin_use_case::*;
pub use uninstall_plugin_use_case::*;
pub use update_skill_use_case::*;

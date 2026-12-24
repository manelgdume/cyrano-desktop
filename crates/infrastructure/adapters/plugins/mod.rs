//! What can be installed, and MCP servers.

mod builtin_hooks;
mod builtin_skills;
pub mod curated_plugins_adapter;
pub mod fs_skill_files_adapter;
pub mod git_skill_packages_adapter;
pub mod mcp_registry_adapter;
mod mcp_registry_entries;
pub mod mcp_servers_adapter;
mod popular_servers;
mod skill_folders;
pub mod suggested_skills_adapter;

pub use curated_plugins_adapter::*;
pub use fs_skill_files_adapter::*;
pub use git_skill_packages_adapter::*;
pub use mcp_registry_adapter::*;
pub use mcp_servers_adapter::*;
pub use suggested_skills_adapter::*;

use crate::entities::CatalogInput;
use crate::value_objects::{PluginCategory, PluginSpec};

/// A plugin that can be installed: one the app suggests, or an MCP server of the official registry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub spec: PluginSpec,
    /// None for one of the registry, and where there are too few to group.
    pub category: Option<PluginCategory>,
    pub homepage: Option<String>,
    /// Values to ask for before installing it.
    pub inputs: Vec<CatalogInput>,
}

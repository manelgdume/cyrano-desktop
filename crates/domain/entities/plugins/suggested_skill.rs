use crate::value_objects::PluginCategory;

/// A well-known skill of a public repository, brought from there when it is installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuggestedSkill {
    /// The source of the plugin once it is installed.
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: PluginCategory,
    /// The page of its folder.
    pub source: String,
    /// Its folder in the repository.
    pub path: String,
}

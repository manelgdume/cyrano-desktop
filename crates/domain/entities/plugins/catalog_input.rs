use serde::{Deserialize, Serialize};

/// A value the user gives when installing a catalog entry: an environment variable of a local
/// server or a header of a remote one, named as the server expects it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogInput {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub required: bool,
    /// Kept in the OS keychain, never in the database.
    #[serde(default)]
    pub secret: bool,
    #[serde(default)]
    pub default: Option<String>,
    /// What the server expects before the value, and the user should not have to type: `Bearer `.
    #[serde(default)]
    pub prefix: Option<String>,
}

use cyrano_domain::entities::CatalogInput;
use serde::Serialize;

/// A value to ask for before installing a catalog entry.
#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CatalogInputResponse {
    pub name: String,
    pub description: String,
    pub required: bool,
    /// Goes to the OS keychain.
    pub secret: bool,
    pub default: Option<String>,
    /// What goes before the value, and the user does not type.
    pub prefix: Option<String>,
}

impl From<CatalogInput> for CatalogInputResponse {
    fn from(input: CatalogInput) -> Self {
        Self {
            name: input.name,
            description: input.description,
            required: input.required,
            secret: input.secret,
            default: input.default,
            prefix: input.prefix,
        }
    }
}

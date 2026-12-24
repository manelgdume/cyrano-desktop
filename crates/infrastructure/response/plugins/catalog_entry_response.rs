use crate::response::{CatalogInputResponse, PluginCategoryResponse, PluginSpecResponse};
use cyrano_domain::entities::CatalogEntry;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CatalogEntryResponse {
    pub id: String,
    pub name: String,
    pub description: String,
    pub spec: PluginSpecResponse,
    pub category: Option<PluginCategoryResponse>,
    pub homepage: Option<String>,
    pub inputs: Vec<CatalogInputResponse>,
}

impl From<CatalogEntry> for CatalogEntryResponse {
    fn from(entry: CatalogEntry) -> Self {
        Self {
            id: entry.id,
            name: entry.name,
            description: entry.description,
            spec: entry.spec.into(),
            category: entry.category.map(Into::into),
            homepage: entry.homepage,
            inputs: entry.inputs.into_iter().map(Into::into).collect(),
        }
    }
}

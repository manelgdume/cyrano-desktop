use crate::response::{CatalogEntryResponse, SuggestedSkillResponse};
use cyrano_application::response::ListCatalogUseCaseResponse;

/// Output of [`list_catalog_command`](crate::commands::plugins::list_catalog_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ListCatalogCommandResponse {
    pub entries: Vec<CatalogEntryResponse>,
    pub skills: Vec<SuggestedSkillResponse>,
}

impl From<ListCatalogUseCaseResponse> for ListCatalogCommandResponse {
    fn from(response: ListCatalogUseCaseResponse) -> Self {
        Self {
            entries: response.entries.into_iter().map(Into::into).collect(),
            skills: response.skills.into_iter().map(Into::into).collect(),
        }
    }
}

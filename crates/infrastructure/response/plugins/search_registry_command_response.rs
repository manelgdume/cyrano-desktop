use crate::response::CatalogEntryResponse;
use cyrano_application::response::SearchRegistryUseCaseResponse;

/// Output of [`search_registry_command`](crate::commands::plugins::search_registry_command).
#[derive(Debug, Clone, serde::Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SearchRegistryCommandResponse {
    pub entries: Vec<CatalogEntryResponse>,
    /// Pass it back for the next page; `null` on the last one.
    pub next_cursor: Option<String>,
}

impl From<SearchRegistryUseCaseResponse> for SearchRegistryCommandResponse {
    fn from(response: SearchRegistryUseCaseResponse) -> Self {
        Self {
            entries: response.entries.into_iter().map(Into::into).collect(),
            next_cursor: response.next_cursor,
        }
    }
}

use cyrano_domain::entities::CatalogEntry;

/// What [`SearchRegistryUseCase`](crate::use_cases::plugins::SearchRegistryUseCase) gives back.
#[derive(Debug, PartialEq, Eq)]
pub struct SearchRegistryUseCaseResponse {
    pub entries: Vec<CatalogEntry>,
    /// Pass it back for the next page; `None` on the last one.
    pub next_cursor: Option<String>,
}

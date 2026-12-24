use crate::entities::CatalogEntry;

/// One page of what a search of the registry finds.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CatalogPage {
    pub entries: Vec<CatalogEntry>,
    /// Pass it back to get the next page; `None` on the last one.
    pub next_cursor: Option<String>,
}

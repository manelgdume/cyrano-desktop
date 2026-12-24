use crate::entities::CatalogEntry;

/// The plugins the app suggests: well-known MCP servers, and its own skills and hooks.
#[cfg_attr(feature = "mocks", mockall::automock)]
pub trait ListCuratedPlugins: Send + Sync {
    fn execute(&self) -> Vec<CatalogEntry>;
}

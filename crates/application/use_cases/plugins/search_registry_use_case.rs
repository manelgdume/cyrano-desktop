use crate::request::SearchRegistryUseCaseRequest;
use crate::response::SearchRegistryUseCaseResponse;
use cyrano_domain::ports::{SearchPluginRegistry, SearchPluginRegistryInput};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`SearchRegistryUseCase`] needs.
pub struct SearchRegistryUseCaseDeps {
    pub registry: Arc<dyn SearchPluginRegistry>,
}

/// Looks for MCP servers in the official registry, a page at a time.
pub struct SearchRegistryUseCase {
    deps: SearchRegistryUseCaseDeps,
}

/// The registry refuses a shorter search.
const MIN_SEARCH: usize = 3;

#[cfg_attr(feature = "mocks", mockall::automock)]
impl SearchRegistryUseCase {
    pub fn new(deps: SearchRegistryUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: SearchRegistryUseCaseRequest,
    ) -> Result<SearchRegistryUseCaseResponse, DomainError> {
        let search = request.search.trim();
        if search.chars().count() < MIN_SEARCH {
            return Ok(SearchRegistryUseCaseResponse {
                entries: Vec::new(),
                next_cursor: None,
            });
        }
        let page = self
            .deps
            .registry
            .execute(SearchPluginRegistryInput {
                search,
                cursor: request.cursor.as_deref().filter(|cursor| !cursor.is_empty()),
            })
            .await?;
        Ok(SearchRegistryUseCaseResponse {
            entries: page.entries,
            next_cursor: page.next_cursor,
        })
    }
}

#[cfg(test)]
#[path = "search_registry_use_case_tests.rs"]
mod tests;

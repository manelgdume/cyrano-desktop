use crate::response::ListCatalogUseCaseResponse;
use cyrano_domain::ports::{ListCuratedPlugins, ListSuggestedSkills};
use std::sync::Arc;

/// What [`ListCatalogUseCase`] needs.
pub struct ListCatalogUseCaseDeps {
    pub curated: Arc<dyn ListCuratedPlugins>,
    pub suggested_skills: Arc<dyn ListSuggestedSkills>,
}

/// The plugins the app suggests. The caller leaves out those already installed.
pub struct ListCatalogUseCase {
    deps: ListCatalogUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ListCatalogUseCase {
    pub fn new(deps: ListCatalogUseCaseDeps) -> Self {
        Self { deps }
    }

    pub fn execute(&self) -> ListCatalogUseCaseResponse {
        ListCatalogUseCaseResponse {
            entries: self.deps.curated.execute(),
            skills: self.deps.suggested_skills.execute(),
        }
    }
}

#[cfg(test)]
#[path = "list_catalog_use_case_tests.rs"]
mod tests;

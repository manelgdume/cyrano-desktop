//! The models the picker shows.

use crate::request::FilterVisibleModelsServiceRequest;
use crate::response::FilterVisibleModelsServiceResponse;

#[derive(Debug, Default, Clone, Copy)]
pub struct FilterVisibleModelsService;

impl FilterVisibleModelsService {
    pub fn new() -> Self {
        Self
    }

    /// Hidden ones removed, duplicates dropped, cloud before local.
    pub fn execute(
        &self,
        input: FilterVisibleModelsServiceRequest<'_>,
    ) -> FilterVisibleModelsServiceResponse {
        let mut seen = std::collections::HashSet::new();
        let mut visible: Vec<_> = input
            .models
            .iter()
            .filter(|model| !input.hidden.contains(&model.model.key()))
            .filter(|model| seen.insert(model.model.key()))
            .cloned()
            .collect();
        visible.sort_by_key(|model| model.local);
        FilterVisibleModelsServiceResponse { models: visible }
    }
}

#[cfg(test)]
#[path = "filter_visible_models_service_tests.rs"]
mod tests;

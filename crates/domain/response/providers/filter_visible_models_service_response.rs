use crate::entities::ModelInfo;

/// What [`FilterVisibleModelsService`](crate::services::FilterVisibleModelsService) gives back.
pub struct FilterVisibleModelsServiceResponse {
    pub models: Vec<ModelInfo>,
}

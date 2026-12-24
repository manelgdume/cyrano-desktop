use cyrano_domain::entities::ModelInfo;

/// What [`ListVisibleModelsService`](crate::services::ListVisibleModelsService) gives back.
pub struct ListVisibleModelsServiceResponse {
    pub models: Vec<ModelInfo>,
}

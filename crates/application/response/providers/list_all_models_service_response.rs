use cyrano_domain::entities::ModelInfo;

/// What [`ListAllModelsService`](crate::services::ListAllModelsService) gives back.
pub struct ListAllModelsServiceResponse {
    pub models: Vec<ModelInfo>,
}

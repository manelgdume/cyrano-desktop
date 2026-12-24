use cyrano_domain::entities::ModelInfo;

/// What [`ListModelsUseCase`](crate::use_cases::providers::ListModelsUseCase) gives back.
pub struct ListModelsUseCaseResponse {
    pub models: Vec<ModelInfo>,
}

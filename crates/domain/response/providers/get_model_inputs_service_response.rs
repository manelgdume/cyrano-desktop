use crate::value_objects::ModelInputs;

/// What [`GetModelInputsService`](crate::services::GetModelInputsService) gives back.
pub struct GetModelInputsServiceResponse {
    pub inputs: ModelInputs,
}

use crate::value_objects::ModelOptions;

/// What [`GetModelOptionsService`](crate::services::GetModelOptionsService) gives back.
pub struct GetModelOptionsServiceResponse {
    pub options: ModelOptions,
}

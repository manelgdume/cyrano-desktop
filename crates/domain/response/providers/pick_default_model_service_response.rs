use crate::value_objects::ModelRef;

/// What [`PickDefaultModelService`](crate::services::PickDefaultModelService) gives back.
pub struct PickDefaultModelServiceResponse {
    pub model: Option<ModelRef>,
}

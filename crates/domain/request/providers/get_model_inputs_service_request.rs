use crate::value_objects::ModelRef;

/// What [`GetModelInputsService`](crate::services::GetModelInputsService) takes.
pub struct GetModelInputsServiceRequest<'a> {
    pub model: &'a ModelRef,
}

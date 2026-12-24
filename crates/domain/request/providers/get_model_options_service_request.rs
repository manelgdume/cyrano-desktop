use crate::value_objects::ModelRef;

/// What [`GetModelOptionsService`](crate::services::GetModelOptionsService) takes.
pub struct GetModelOptionsServiceRequest<'a> {
    pub model: &'a ModelRef,
}

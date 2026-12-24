use cyrano_domain::value_objects::ModelRef;

/// What [`ResolveModelService`](crate::services::ResolveModelService) gives back.
pub struct ResolveModelServiceResponse {
    pub model: ModelRef,
}

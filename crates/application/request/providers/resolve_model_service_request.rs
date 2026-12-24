use cyrano_domain::value_objects::ModelRef;

/// What [`ResolveModelService`](crate::services::ResolveModelService) takes.
pub struct ResolveModelServiceRequest<'a> {
    pub session_model: Option<&'a ModelRef>,
}

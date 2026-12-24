use cyrano_domain::value_objects::ModelRef;

/// What [`FindModelPriceService`](crate::services::FindModelPriceService) takes.
pub struct FindModelPriceServiceRequest<'a> {
    pub model: &'a ModelRef,
}

use cyrano_domain::entities::CustomEndpointId;

/// What [`DeleteCustomEndpointUseCase`](crate::use_cases::providers::DeleteCustomEndpointUseCase) takes.
pub struct DeleteCustomEndpointUseCaseRequest {
    pub id: CustomEndpointId,
}

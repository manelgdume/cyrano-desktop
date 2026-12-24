use cyrano_domain::entities::Settings;

/// What [`DeleteCustomEndpointUseCase`](crate::use_cases::providers::DeleteCustomEndpointUseCase) gives back.
pub struct DeleteCustomEndpointUseCaseResponse {
    pub settings: Settings,
}

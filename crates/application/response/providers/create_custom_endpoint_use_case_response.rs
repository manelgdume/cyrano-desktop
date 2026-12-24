use cyrano_domain::entities::Settings;

/// What [`CreateCustomEndpointUseCase`](crate::use_cases::providers::CreateCustomEndpointUseCase) gives back.
pub struct CreateCustomEndpointUseCaseResponse {
    pub settings: Settings,
}

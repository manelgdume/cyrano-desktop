use crate::use_cases::providers::ProviderStatus;

/// What [`ListProvidersUseCase`](crate::use_cases::providers::ListProvidersUseCase) gives back.
pub struct ListProvidersUseCaseResponse {
    pub providers: Vec<ProviderStatus>,
}

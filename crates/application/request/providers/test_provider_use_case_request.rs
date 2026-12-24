/// What [`TestProviderUseCase`](crate::use_cases::providers::TestProviderUseCase) takes.
pub struct TestProviderUseCaseRequest<'a> {
    pub provider_id: &'a str,
}

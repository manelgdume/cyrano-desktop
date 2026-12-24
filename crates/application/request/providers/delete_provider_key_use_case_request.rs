/// What [`DeleteProviderKeyUseCase`](crate::use_cases::providers::DeleteProviderKeyUseCase) takes.
pub struct DeleteProviderKeyUseCaseRequest<'a> {
    pub provider_id: &'a str,
}

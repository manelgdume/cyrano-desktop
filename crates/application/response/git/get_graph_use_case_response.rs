use cyrano_domain::entities::Commit;

/// What [`GetGraphUseCase`](crate::use_cases::git::GetGraphUseCase) gives back.
pub struct GetGraphUseCaseResponse {
    pub commits: Vec<Commit>,
}

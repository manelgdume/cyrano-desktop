/// What [`SearchSessionsUseCase`](crate::use_cases::sessions::SearchSessionsUseCase) takes.
pub struct SearchSessionsUseCaseRequest<'a> {
    pub query: &'a str,
}

use cyrano_domain::entities::SessionOverview;

/// What [`ListSessionsUseCase`](crate::use_cases::sessions::ListSessionsUseCase) gives back.
pub struct ListSessionsUseCaseResponse {
    pub sessions: Vec<SessionOverview>,
}

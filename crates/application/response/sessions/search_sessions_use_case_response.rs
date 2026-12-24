use cyrano_domain::entities::SessionOverview;

/// What [`SearchSessionsUseCase`](crate::use_cases::sessions::SearchSessionsUseCase) gives back.
pub struct SearchSessionsUseCaseResponse {
    pub sessions: Vec<SessionOverview>,
}

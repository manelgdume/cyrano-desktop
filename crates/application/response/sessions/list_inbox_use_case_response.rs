use cyrano_domain::entities::SessionOverview;

/// What [`ListInboxUseCase`](crate::use_cases::sessions::ListInboxUseCase) gives back.
pub struct ListInboxUseCaseResponse {
    pub sessions: Vec<SessionOverview>,
}

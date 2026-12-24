use cyrano_domain::entities::SessionId;

/// What [`GetSessionHistoryUseCase`](crate::use_cases::sessions::GetSessionHistoryUseCase) takes.
pub struct GetSessionHistoryUseCaseRequest {
    pub session_id: SessionId,
}

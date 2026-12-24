use cyrano_domain::entities::SessionId;

/// What [`StopSessionUseCase`](crate::use_cases::sessions::StopSessionUseCase) takes.
pub struct StopSessionUseCaseRequest {
    pub session_id: SessionId,
}

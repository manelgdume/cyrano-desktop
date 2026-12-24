use cyrano_domain::entities::SessionId;

/// What [`DeleteSessionUseCase`](crate::use_cases::sessions::DeleteSessionUseCase) takes.
pub struct DeleteSessionUseCaseRequest {
    pub id: SessionId,
}

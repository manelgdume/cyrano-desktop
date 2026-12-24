use cyrano_domain::entities::SessionId;

/// What [`ArchiveSessionUseCase`](crate::use_cases::sessions::ArchiveSessionUseCase) takes.
pub struct ArchiveSessionUseCaseRequest {
    pub id: SessionId,
}

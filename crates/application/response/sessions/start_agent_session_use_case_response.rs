use cyrano_domain::entities::Session;

/// What [`StartAgentSessionUseCase`](crate::use_cases::sessions::StartAgentSessionUseCase) gives back.
pub struct StartAgentSessionUseCaseResponse {
    pub session: Session,
}

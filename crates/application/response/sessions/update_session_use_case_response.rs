use cyrano_domain::entities::Session;

/// What [`UpdateSessionUseCase`](crate::use_cases::sessions::UpdateSessionUseCase) gives back.
pub struct UpdateSessionUseCaseResponse {
    pub session: Session,
}

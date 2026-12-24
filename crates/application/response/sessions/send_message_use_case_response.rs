use cyrano_domain::entities::Message;

/// What [`SendMessageUseCase`](crate::use_cases::sessions::SendMessageUseCase) gives back.
pub struct SendMessageUseCaseResponse {
    pub message: Message,
}

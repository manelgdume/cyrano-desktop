use cyrano_domain::entities::TerminalState;

/// What [`OpenTerminalUseCase`](crate::use_cases::terminals::OpenTerminalUseCase) gives back.
pub struct OpenTerminalUseCaseResponse {
    pub terminal: TerminalState,
}

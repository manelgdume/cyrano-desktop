use cyrano_domain::entities::TerminalState;

/// What [`ReopenTerminalUseCase`](crate::use_cases::terminals::ReopenTerminalUseCase) gives back.
pub struct ReopenTerminalUseCaseResponse {
    pub terminal: TerminalState,
}

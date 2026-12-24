use cyrano_domain::entities::TerminalId;

/// What [`CloseTerminalUseCase`](crate::use_cases::terminals::CloseTerminalUseCase) takes.
pub struct CloseTerminalUseCaseRequest {
    pub id: TerminalId,
}

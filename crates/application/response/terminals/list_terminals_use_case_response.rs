use cyrano_domain::entities::TerminalState;

/// What [`ListTerminalsUseCase`](crate::use_cases::terminals::ListTerminalsUseCase) gives back.
pub struct ListTerminalsUseCaseResponse {
    pub terminals: Vec<TerminalState>,
}

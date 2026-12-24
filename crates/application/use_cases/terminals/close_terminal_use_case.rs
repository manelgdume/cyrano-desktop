use crate::request::CloseTerminalUseCaseRequest;
use cyrano_domain::ports::KillShell;
use cyrano_domain::repositories::TerminalRepository;
use cyrano_shared::errors::{DomainError, OrLog};
use std::sync::Arc;

/// What [`CloseTerminalUseCase`] needs.
pub struct CloseTerminalUseCaseDeps {
    pub terminals: Arc<dyn TerminalRepository>,
    pub kill: Arc<dyn KillShell>,
}

/// Closing the tab kills the shell and forgets the terminal.
pub struct CloseTerminalUseCase {
    deps: CloseTerminalUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl CloseTerminalUseCase {
    pub fn new(deps: CloseTerminalUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self, request: CloseTerminalUseCaseRequest) -> Result<(), DomainError> {
        let CloseTerminalUseCaseRequest { id } = request;
        self.deps.kill.execute(id).or_log("close the shell of a terminal");
        self.deps.terminals.delete(id).await?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "close_terminal_use_case_tests.rs"]
mod tests;

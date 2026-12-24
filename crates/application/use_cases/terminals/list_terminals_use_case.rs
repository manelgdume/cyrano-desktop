use crate::response::ListTerminalsUseCaseResponse;
use cyrano_domain::entities::TerminalState;
use cyrano_domain::ports::IsShellOpen;
use cyrano_domain::repositories::TerminalRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ListTerminalsUseCase`] needs.
pub struct ListTerminalsUseCaseDeps {
    pub terminals: Arc<dyn TerminalRepository>,
    pub is_open: Arc<dyn IsShellOpen>,
}

/// The terminal tabs of every project, oldest first.
pub struct ListTerminalsUseCase {
    deps: ListTerminalsUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ListTerminalsUseCase {
    pub fn new(deps: ListTerminalsUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self) -> Result<ListTerminalsUseCaseResponse, DomainError> {
        let terminals = self.deps.terminals.list().await?;
        Ok(ListTerminalsUseCaseResponse {
            terminals: terminals
                .into_iter()
                .map(|terminal| TerminalState {
                    is_open: self.deps.is_open.execute(terminal.id),
                    terminal,
                })
                .collect(),
        })
    }
}

#[cfg(test)]
#[path = "list_terminals_use_case_tests.rs"]
mod tests;

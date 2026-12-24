use crate::request::WriteTerminalUseCaseRequest;
use cyrano_domain::ports::{WriteShell, WriteShellInput};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`WriteTerminalUseCase`] needs.
pub struct WriteTerminalUseCaseDeps {
    pub write: Arc<dyn WriteShell>,
}

/// Keystrokes typed in a terminal tab.
pub struct WriteTerminalUseCase {
    deps: WriteTerminalUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl WriteTerminalUseCase {
    pub fn new(deps: WriteTerminalUseCaseDeps) -> Self {
        Self { deps }
    }

    pub fn execute(&self, input: WriteTerminalUseCaseRequest) -> Result<(), DomainError> {
        self.deps
            .write
            .execute(WriteShellInput {
                id: input.id,
                data: input.data.as_bytes(),
            })
            .map_err(DomainError::from)
    }
}

#[cfg(test)]
#[path = "write_terminal_use_case_tests.rs"]
mod tests;

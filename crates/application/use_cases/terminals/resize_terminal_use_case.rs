use crate::request::ResizeTerminalUseCaseRequest;
use cyrano_domain::ports::{ResizeShell, ResizeShellInput};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ResizeTerminalUseCase`] needs.
pub struct ResizeTerminalUseCaseDeps {
    pub resize: Arc<dyn ResizeShell>,
}

pub struct ResizeTerminalUseCase {
    deps: ResizeTerminalUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ResizeTerminalUseCase {
    pub fn new(deps: ResizeTerminalUseCaseDeps) -> Self {
        Self { deps }
    }

    pub fn execute(&self, input: ResizeTerminalUseCaseRequest) -> Result<(), DomainError> {
        self.deps
            .resize
            .execute(ResizeShellInput {
                id: input.id,
                cols: input.cols.max(10),
                rows: input.rows.max(4),
            })
            .map_err(DomainError::from)
    }
}

#[cfg(test)]
#[path = "resize_terminal_use_case_tests.rs"]
mod tests;

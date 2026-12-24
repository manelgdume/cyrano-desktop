use crate::request::ReopenTerminalUseCaseRequest;
use crate::response::ReopenTerminalUseCaseResponse;
use cyrano_domain::entities::TerminalState;
use cyrano_domain::exceptions::TerminalError;
use cyrano_domain::ports::{IsShellOpen, SpawnShell, SpawnShellInput};
use cyrano_domain::repositories::TerminalRepository;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`ReopenTerminalUseCase`] needs.
pub struct ReopenTerminalUseCaseDeps {
    pub terminals: Arc<dyn TerminalRepository>,
    pub is_open: Arc<dyn IsShellOpen>,
    pub spawn: Arc<dyn SpawnShell>,
}

/// Restarts the shell of a terminal tab whose process exited (app restart, `exit`).
pub struct ReopenTerminalUseCase {
    deps: ReopenTerminalUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl ReopenTerminalUseCase {
    pub fn new(deps: ReopenTerminalUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        input: ReopenTerminalUseCaseRequest,
    ) -> Result<ReopenTerminalUseCaseResponse, DomainError> {
        let ReopenTerminalUseCaseRequest { id, cols, rows } = input;
        let terminal = self
            .deps
            .terminals
            .get(id)
            .await?
            .ok_or_else(|| TerminalError::NotFound(id.to_string()))?;
        if !self.deps.is_open.execute(id) {
            self.deps.spawn.execute(SpawnShellInput {
                id,
                cwd: &terminal.cwd,
                cols: cols.max(10),
                rows: rows.max(4),
            })?;
        }
        Ok(ReopenTerminalUseCaseResponse {
            terminal: TerminalState {
                terminal,
                is_open: true,
            },
        })
    }
}

#[cfg(test)]
#[path = "reopen_terminal_use_case_tests.rs"]
mod tests;

use crate::request::{GetProjectServiceRequest, GetSessionServiceRequest, OpenTerminalUseCaseRequest};
use crate::response::OpenTerminalUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{GetProjectService, GetSessionService};
use cyrano_domain::entities::{Project, ProjectId, SessionId, Terminal, TerminalId, TerminalState};
use cyrano_domain::ports::{CurrentTime, GenerateId, SpawnShell, SpawnShellInput};
use cyrano_domain::repositories::TerminalRepository;
use cyrano_shared::errors::{DomainError, OrLog};
use std::collections::HashSet;
use std::sync::Arc;

/// What [`OpenTerminalUseCase`] needs.
pub struct OpenTerminalUseCaseDeps {
    pub get_project: Arc<GetProjectService>,
    pub get_session: Arc<GetSessionService>,
    pub terminals: Arc<dyn TerminalRepository>,
    pub spawn: Arc<dyn SpawnShell>,
    pub ids: Arc<dyn GenerateId>,
    pub clock: Arc<dyn CurrentTime>,
}

/// "New terminal": a shell in the project folder, or in an agent's worktree.
pub struct OpenTerminalUseCase {
    deps: OpenTerminalUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl OpenTerminalUseCase {
    pub fn new(deps: OpenTerminalUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        input: OpenTerminalUseCaseRequest,
    ) -> Result<OpenTerminalUseCaseResponse, DomainError> {
        let project = self
            .deps
            .get_project
            .execute(GetProjectServiceRequest { id: input.project_id })
            .await?
            .project;
        let (cwd, branch) = self.terminal_location(&project, input.in_session).await?;
        let title = self.next_terminal_title(project.id).await?;
        let terminal = Terminal {
            id: TerminalId(self.deps.ids.execute()),
            project_id: project.id,
            title,
            branch,
            cwd,
            created_at: self.deps.clock.execute(),
        };
        self.deps.terminals.create(&terminal).await?;
        let spawned = self.deps.spawn.execute(SpawnShellInput {
            id: terminal.id,
            cwd: &terminal.cwd,
            cols: input.cols.max(10),
            rows: input.rows.max(4),
        });
        if let Err(error) = spawned {
            // Without its shell there is no terminal. The user is told why it did not start.
            self.deps
                .terminals
                .delete(terminal.id)
                .await
                .or_log("delete a terminal whose shell did not start");
            return Err(error.into());
        }
        Ok(OpenTerminalUseCaseResponse {
            terminal: TerminalState {
                terminal,
                is_open: true,
            },
        })
    }
}

impl OpenTerminalUseCase {
    /// Folder and branch of the shell: the agent's worktree when asked for one that has it,
    /// otherwise the project root.
    async fn terminal_location(
        &self,
        project: &Project,
        in_session: Option<SessionId>,
    ) -> Result<(String, Option<String>), DomainError> {
        let Some(id) = in_session else {
            return Ok((project.root_path.clone(), None));
        };
        let agent = self
            .deps
            .get_session
            .execute(GetSessionServiceRequest { id })
            .await?
            .session;
        Ok(match agent.worktree_path {
            Some(worktree) => (worktree, agent.branch),
            None => (project.root_path.clone(), None),
        })
    }

    /// "Terminal N", with the first number no terminal of the project has.
    async fn next_terminal_title(&self, project_id: ProjectId) -> Result<String, DomainError> {
        let taken: HashSet<String> = self
            .deps
            .terminals
            .list_by_project(project_id)
            .await?
            .into_iter()
            .map(|terminal| terminal.title)
            .collect();
        let mut number = 1;
        while taken.contains(&Self::title(number)) {
            number += 1;
        }
        Ok(Self::title(number))
    }

    fn title(number: usize) -> String {
        format!("Terminal {number}")
    }
}

#[cfg(test)]
#[path = "open_terminal_use_case_tests.rs"]
mod tests;

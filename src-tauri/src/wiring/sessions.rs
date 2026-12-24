//! Projects, sessions and their history.

use super::agent::AgentWiring;
use super::base::Core;
use cyrano_application::services::{
    ListRewindFilesService, ListRewindFilesServiceDeps, ListSessionOverviewsService,
    ListSessionOverviewsServiceDeps, PurgeSessionService, PurgeSessionServiceDeps, RemoveWorktreeService,
    RemoveWorktreeServiceDeps, StopAgentsService, StopAgentsServiceDeps, StoreAttachmentsService,
    StoreAttachmentsServiceDeps,
};
use cyrano_application::use_cases::{projects, sessions};
use std::sync::Arc;
use tauri::{AppHandle, Manager, Runtime};

pub(super) struct SessionsWiring;

impl SessionsWiring {
    pub(super) fn register<R: Runtime>(app: &AppHandle<R>, core: &Core, agent: &AgentWiring) {
        let remove_worktree = Arc::new(RemoveWorktreeService::new(RemoveWorktreeServiceDeps {
            delete_worktree: core.git.worktrees.clone(),
        }));
        let purge = Arc::new(PurgeSessionService::new(PurgeSessionServiceDeps {
            sessions: core.repositories.sessions.clone(),
            projects: core.repositories.projects.clone(),
            attachments: core.repositories.attachments.clone(),
            remove_worktree: remove_worktree.clone(),
            terminals: core.repositories.terminals.clone(),
            kill_shell: core.shells.clone(),
            delete_checkpoints: core.git.checkpoints.clone(),
            delete_branch: core.git.branches.clone(),
        }));
        let stop_agents = Arc::new(StopAgentsService::new(StopAgentsServiceDeps {
            runs: core.repositories.runs.clone(),
            stop: core.runs.clone(),
        }));
        Self::register_projects(app, core, stop_agents.clone(), purge.clone());
        Self::register_lifecycle(app, core, stop_agents.clone(), remove_worktree, purge.clone());
        Self::register_run(app, core, agent, stop_agents.clone());
        Self::register_rewind(app, core, stop_agents);
        Self::register_fork(app, core, agent, purge);
        Self::register_lookups(app, core);
    }

    fn register_projects<R: Runtime>(
        app: &AppHandle<R>,
        core: &Core,
        stop_agents: Arc<StopAgentsService>,
        purge: Arc<PurgeSessionService>,
    ) {
        app.manage(projects::ListProjectsUseCase::new(
            projects::ListProjectsUseCaseDeps {
                projects: core.repositories.projects.clone(),
            },
        ));
        app.manage(projects::CreateProjectUseCase::new(
            projects::CreateProjectUseCaseDeps {
                projects: core.repositories.projects.clone(),
                ids: core.ids.clone(),
                clock: core.clock.clone(),
                file_exists: core.files.clone(),
            },
        ));
        app.manage(projects::DeleteProjectUseCase::new(
            projects::DeleteProjectUseCaseDeps {
                get_project: core.get_project.clone(),
                projects: core.repositories.projects.clone(),
                sessions: core.repositories.sessions.clone(),
                terminals: core.repositories.terminals.clone(),
                stop_agents,
                purge,
                kill_shell: core.shells.clone(),
            },
        ));
    }

    /// Starting, changing, archiving and deleting sessions.
    fn register_lifecycle<R: Runtime>(
        app: &AppHandle<R>,
        core: &Core,
        stop_agents: Arc<StopAgentsService>,
        remove_worktree: Arc<RemoveWorktreeService>,
        purge: Arc<PurgeSessionService>,
    ) {
        app.manage(sessions::StartAgentSessionUseCase::new(
            sessions::StartAgentSessionUseCaseDeps {
                get_project: core.get_project.clone(),
                sessions: core.repositories.sessions.clone(),
                settings: core.repositories.settings.clone(),
                ids: core.ids.clone(),
                clock: core.clock.clone(),
            },
        ));
        app.manage(sessions::UpdateSessionUseCase::new(
            sessions::UpdateSessionUseCaseDeps {
                get_session: core.get_session.clone(),
                runs: core.repositories.runs.clone(),
                update_session: core.update_session.clone(),
            },
        ));
        app.manage(sessions::ArchiveSessionUseCase::new(
            sessions::ArchiveSessionUseCaseDeps {
                stop_agents: stop_agents.clone(),
                update_session: core.update_session.clone(),
                projects: core.repositories.projects.clone(),
                remove_worktree,
            },
        ));
        app.manage(sessions::DeleteSessionUseCase::new(
            sessions::DeleteSessionUseCaseDeps {
                stop_agents,
                get_session: core.get_session.clone(),
                purge,
            },
        ));
    }

    /// Sending prompts, stopping the agent and answering what it asks.
    fn register_run<R: Runtime>(
        app: &AppHandle<R>,
        core: &Core,
        agent: &AgentWiring,
        stop_agents: Arc<StopAgentsService>,
    ) {
        app.manage(sessions::SendMessageUseCase::new(
            sessions::SendMessageUseCaseDeps {
                get_session: core.get_session.clone(),
                runs: core.repositories.runs.clone(),
                store_attachments: Arc::new(StoreAttachmentsService::new(StoreAttachmentsServiceDeps {
                    attachments: core.repositories.attachments.clone(),
                    extract_text: core.office_text.clone(),
                    ids: core.ids.clone(),
                })),
                start_agent: agent.start_agent.clone(),
                update_session: core.update_session.clone(),
                ids: core.ids.clone(),
                clock: core.clock.clone(),
            },
        ));
        app.manage(sessions::StopSessionUseCase::new(
            sessions::StopSessionUseCaseDeps { stop_agents },
        ));
        app.manage(sessions::StopAllSessionsUseCase::new(
            sessions::StopAllSessionsUseCaseDeps {
                runs: core.repositories.runs.clone(),
                stop: core.runs.clone(),
            },
        ));
        app.manage(sessions::ResolvePermissionUseCase::new(
            sessions::ResolvePermissionUseCaseDeps {
                answer: core.permissions.clone(),
            },
        ));
    }

    fn register_rewind<R: Runtime>(app: &AppHandle<R>, core: &Core, stop_agents: Arc<StopAgentsService>) {
        let list_files = Arc::new(ListRewindFilesService::new(ListRewindFilesServiceDeps {
            list_checkpoints: core.git.checkpoints.clone(),
            list_changes: core.git.checkpoints.clone(),
        }));
        app.manage(sessions::ListRewindFilesUseCase::new(
            sessions::ListRewindFilesUseCaseDeps {
                get_session: core.get_session.clone(),
                get_project: core.get_project.clone(),
                messages: core.repositories.messages.clone(),
                list_files: list_files.clone(),
            },
        ));
        app.manage(sessions::RewindSessionUseCase::new(
            sessions::RewindSessionUseCaseDeps {
                stop_agents,
                get_session: core.get_session.clone(),
                get_project: core.get_project.clone(),
                messages: core.repositories.messages.clone(),
                attachments: core.repositories.attachments.clone(),
                list_files,
                restore: core.git.checkpoints.clone(),
                events: core.events.clone(),
                update_session: core.update_session.clone(),
            },
        ));
    }

    fn register_fork<R: Runtime>(
        app: &AppHandle<R>,
        core: &Core,
        agent: &AgentWiring,
        purge: Arc<PurgeSessionService>,
    ) {
        app.manage(sessions::ForkSessionUseCase::new(
            sessions::ForkSessionUseCaseDeps {
                get_session: core.get_session.clone(),
                sessions: core.repositories.sessions.clone(),
                get_project: core.get_project.clone(),
                messages: core.repositories.messages.clone(),
                attachments: core.repositories.attachments.clone(),
                runs: core.repositories.runs.clone(),
                tool_calls: core.repositories.tool_calls.clone(),
                worktrees: agent.worktrees.clone(),
                purge,
                save_checkpoint: core.git.checkpoints.clone(),
                has_checkpoint: core.git.checkpoints.clone(),
                restore_checkpoint: core.git.checkpoints.clone(),
                delete_checkpoints: core.git.checkpoints.clone(),
                events: core.events.clone(),
                ids: core.ids.clone(),
                clock: core.clock.clone(),
            },
        ));
    }

    /// What the UI shows of the sessions.
    fn register_lookups<R: Runtime>(app: &AppHandle<R>, core: &Core) {
        let list_overviews = Arc::new(ListSessionOverviewsService::new(
            ListSessionOverviewsServiceDeps {
                sessions: core.repositories.sessions.clone(),
                runs: core.repositories.runs.clone(),
            },
        ));
        app.manage(sessions::ListSessionsUseCase::new(
            sessions::ListSessionsUseCaseDeps {
                list_overviews: list_overviews.clone(),
            },
        ));
        app.manage(sessions::ListInboxUseCase::new(sessions::ListInboxUseCaseDeps {
            list_overviews: list_overviews.clone(),
        }));
        app.manage(sessions::SearchSessionsUseCase::new(
            sessions::SearchSessionsUseCaseDeps {
                list_overviews,
                sessions: core.repositories.sessions.clone(),
            },
        ));
        app.manage(sessions::GetSessionHistoryUseCase::new(
            sessions::GetSessionHistoryUseCaseDeps {
                messages: core.repositories.messages.clone(),
                tool_calls: core.repositories.tool_calls.clone(),
                pending: core.permissions.clone(),
            },
        ));
        app.manage(sessions::GetAttachmentUseCase::new(
            sessions::GetAttachmentUseCaseDeps {
                attachments: core.repositories.attachments.clone(),
            },
        ));
    }
}

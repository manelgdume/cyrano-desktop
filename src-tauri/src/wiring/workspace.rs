//! Git, files and terminals of a session's working directory.

use super::base::Core;
use cyrano_application::services::{
    AnnounceChangesService, AnnounceChangesServiceDeps, ListRepoWorktreesService,
    ListRepoWorktreesServiceDeps, ResolveGitDirService, ResolveGitDirServiceDeps, ResolveRepoDirService,
    ResolveRepoDirServiceDeps,
};
use cyrano_application::use_cases::{git, terminals};
use std::sync::Arc;
use tauri::{AppHandle, Manager, Runtime};

pub(super) struct WorkspaceWiring;

/// The services the git use cases share.
struct GitServices {
    dir: Arc<ResolveGitDirService>,
    /// Like `dir`, for what only makes sense in a repository.
    repo_dir: Arc<ResolveRepoDirService>,
    announce: Arc<AnnounceChangesService>,
}

impl GitServices {
    fn new(core: &Core) -> Self {
        let dir = Arc::new(ResolveGitDirService::new(ResolveGitDirServiceDeps {
            get_project: core.get_project.clone(),
            get_session: core.get_session.clone(),
        }));
        Self {
            repo_dir: Arc::new(ResolveRepoDirService::new(ResolveRepoDirServiceDeps {
                dir: dir.clone(),
                is_repository: core.git.repositories.clone(),
            })),
            announce: Arc::new(AnnounceChangesService::new(AnnounceChangesServiceDeps {
                events: core.events.clone(),
            })),
            dir,
        }
    }
}

impl WorkspaceWiring {
    pub(super) fn register<R: Runtime>(app: &AppHandle<R>, core: &Core) {
        Self::register_git(app, core);
        Self::register_terminals(app, core);
    }

    fn register_git<R: Runtime>(app: &AppHandle<R>, core: &Core) {
        let git = GitServices::new(core);
        Self::register_files(app, core, &git);
        Self::register_commits(app, core, &git);
        Self::register_stashes(app, core, &git);
        Self::register_branches(app, core, &git);
        Self::register_pull_requests(app, core, &git);
        Self::register_remotes_and_tags(app, core, &git);
        Self::register_worktrees(app, core, &git);
        app.manage(git::ListGitOutputUseCase::new(git::ListGitOutputUseCaseDeps {
            list: core.git.output.clone(),
        }));
    }

    /// The files of the working tree and what changed in them.
    fn register_files<R: Runtime>(app: &AppHandle<R>, core: &Core, git: &GitServices) {
        app.manage(git::GetChangesUseCase::new(git::GetChangesUseCaseDeps {
            dir: git.dir.clone(),
            is_repository: core.git.repositories.clone(),
            get_status: core.git.files.clone(),
        }));
        app.manage(git::GetFileViewUseCase::new(git::GetFileViewUseCaseDeps {
            dir: git.dir.clone(),
            is_repository: core.git.repositories.clone(),
            get_file_versions: core.git.files.clone(),
            read_file: core.files.clone(),
        }));
        app.manage(git::SaveFileUseCase::new(git::SaveFileUseCaseDeps {
            dir: git.dir.clone(),
            announce: git.announce.clone(),
            write_file: core.files.clone(),
        }));
        app.manage(git::ListFilesUseCase::new(git::ListFilesUseCaseDeps {
            dir: git.dir.clone(),
            glob: core.files.clone(),
        }));
        app.manage(git::ListBranchFilesUseCase::new(
            git::ListBranchFilesUseCaseDeps {
                dir: git.repo_dir.clone(),
                list_branch_files: core.git.files.clone(),
            },
        ));
        app.manage(git::GetBranchFileUseCase::new(git::GetBranchFileUseCaseDeps {
            dir: git.repo_dir.clone(),
            get_branch_file: core.git.files.clone(),
        }));
        app.manage(git::ChangeFilesUseCase::new(git::ChangeFilesUseCaseDeps {
            dir: git.repo_dir.clone(),
            announce: git.announce.clone(),
            get_status: core.git.files.clone(),
            stage: core.git.files.clone(),
            unstage: core.git.files.clone(),
            discard: core.git.files.clone(),
        }));
        app.manage(git::GetWorkdirUseCase::new(git::GetWorkdirUseCaseDeps {
            dir: git.dir.clone(),
        }));
    }

    /// Committing, exchanging commits with a remote, and the log.
    fn register_commits<R: Runtime>(app: &AppHandle<R>, core: &Core, git: &GitServices) {
        app.manage(git::CommitChangesUseCase::new(git::CommitChangesUseCaseDeps {
            dir: git.repo_dir.clone(),
            announce: git.announce.clone(),
            get_status: core.git.files.clone(),
            stage: core.git.files.clone(),
            commit: core.git.commits.clone(),
            amend: core.git.commits.clone(),
            push: core.git.branches.clone(),
        }));
        app.manage(git::UndoCommitUseCase::new(git::UndoCommitUseCaseDeps {
            dir: git.repo_dir.clone(),
            announce: git.announce.clone(),
            get_status: core.git.files.clone(),
            undo: core.git.commits.clone(),
        }));
        app.manage(git::SyncBranchUseCase::new(git::SyncBranchUseCaseDeps {
            dir: git.repo_dir.clone(),
            announce: git.announce.clone(),
            get_status: core.git.files.clone(),
            fetch: core.git.remotes.clone(),
            pull: core.git.operations.clone(),
            pull_from: core.git.operations.clone(),
            push: core.git.branches.clone(),
            push_to: core.git.remotes.clone(),
            force_push: core.git.branches.clone(),
        }));
        app.manage(git::GetGraphUseCase::new(git::GetGraphUseCaseDeps {
            dir: git.dir.clone(),
            is_repository: core.git.repositories.clone(),
            get_log: core.git.commits.clone(),
        }));
    }

    fn register_stashes<R: Runtime>(app: &AppHandle<R>, core: &Core, git: &GitServices) {
        app.manage(git::ListStashesUseCase::new(git::ListStashesUseCaseDeps {
            dir: git.dir.clone(),
            is_repository: core.git.repositories.clone(),
            list_stashes: core.git.stashes.clone(),
        }));
        app.manage(git::GetStashUseCase::new(git::GetStashUseCaseDeps {
            dir: git.repo_dir.clone(),
            get_patch: core.git.stashes.clone(),
        }));
        app.manage(git::ChangeStashUseCase::new(git::ChangeStashUseCaseDeps {
            dir: git.repo_dir.clone(),
            announce: git.announce.clone(),
            get_status: core.git.files.clone(),
            list_stashes: core.git.stashes.clone(),
            save: core.git.stashes.clone(),
            apply: core.git.stashes.clone(),
            pop: core.git.stashes.clone(),
            drop: core.git.stashes.clone(),
            clear: core.git.stashes.clone(),
        }));
    }

    /// Branches, and the merges and rebases that stop half way.
    fn register_branches<R: Runtime>(app: &AppHandle<R>, core: &Core, git: &GitServices) {
        app.manage(git::ListBranchesUseCase::new(git::ListBranchesUseCaseDeps {
            dir: git.dir.clone(),
            is_repository: core.git.repositories.clone(),
            list_branches: core.git.branches.clone(),
        }));
        app.manage(git::SwitchBranchUseCase::new(git::SwitchBranchUseCaseDeps {
            dir: git.repo_dir.clone(),
            announce: git.announce.clone(),
            get_status: core.git.files.clone(),
            list_branches: core.git.branches.clone(),
            switch: core.git.branches.clone(),
            create: core.git.branches.clone(),
        }));
        app.manage(git::ChangeBranchUseCase::new(git::ChangeBranchUseCaseDeps {
            dir: git.repo_dir.clone(),
            announce: git.announce.clone(),
            get_status: core.git.files.clone(),
            merge: core.git.operations.clone(),
            rebase: core.git.operations.clone(),
            rename: core.git.branches.clone(),
            delete: core.git.branches.clone(),
            delete_remote: core.git.remotes.clone(),
        }));
        app.manage(git::ResolveOperationUseCase::new(
            git::ResolveOperationUseCaseDeps {
                dir: git.repo_dir.clone(),
                announce: git.announce.clone(),
                get_status: core.git.files.clone(),
                resume: core.git.operations.clone(),
                abort: core.git.operations.clone(),
            },
        ));
    }

    fn register_pull_requests<R: Runtime>(app: &AppHandle<R>, core: &Core, git: &GitServices) {
        app.manage(git::CreatePullRequestUseCase::new(
            git::CreatePullRequestUseCaseDeps {
                dir: git.repo_dir.clone(),
                announce: git.announce.clone(),
                get_default_branch: core.git.branches.clone(),
                push: core.git.branches.clone(),
                create_pull_request: core.git.pull_requests.clone(),
            },
        ));
        app.manage(git::GetPullRequestUseCase::new(git::GetPullRequestUseCaseDeps {
            dir: git.dir.clone(),
            is_repository: core.git.repositories.clone(),
            get_pull_request: core.git.pull_requests.clone(),
        }));
    }

    fn register_remotes_and_tags<R: Runtime>(app: &AppHandle<R>, core: &Core, git: &GitServices) {
        app.manage(git::ListRemotesUseCase::new(git::ListRemotesUseCaseDeps {
            dir: git.dir.clone(),
            is_repository: core.git.repositories.clone(),
            list: core.git.remotes.clone(),
        }));
        app.manage(git::ChangeRemoteUseCase::new(git::ChangeRemoteUseCaseDeps {
            dir: git.repo_dir.clone(),
            announce: git.announce.clone(),
            list: core.git.remotes.clone(),
            add: core.git.remotes.clone(),
            remove: core.git.remotes.clone(),
            fetch: core.git.remotes.clone(),
        }));
        app.manage(git::ListTagsUseCase::new(git::ListTagsUseCaseDeps {
            dir: git.dir.clone(),
            is_repository: core.git.repositories.clone(),
            list: core.git.tags.clone(),
            list_remote: core.git.tags.clone(),
        }));
        app.manage(git::ChangeTagUseCase::new(git::ChangeTagUseCaseDeps {
            dir: git.repo_dir.clone(),
            announce: git.announce.clone(),
            list: core.git.tags.clone(),
            create: core.git.tags.clone(),
            delete: core.git.tags.clone(),
            delete_remote: core.git.tags.clone(),
            push: core.git.tags.clone(),
        }));
    }

    /// Working copies: worktrees and clones.
    fn register_worktrees<R: Runtime>(app: &AppHandle<R>, core: &Core, git: &GitServices) {
        let worktrees = Arc::new(ListRepoWorktreesService::new(ListRepoWorktreesServiceDeps {
            list: core.git.worktrees.clone(),
            sessions: core.repositories.sessions.clone(),
        }));
        app.manage(git::ListWorktreesUseCase::new(git::ListWorktreesUseCaseDeps {
            dir: git.dir.clone(),
            is_repository: core.git.repositories.clone(),
            list: worktrees.clone(),
        }));
        app.manage(git::ChangeWorktreeUseCase::new(git::ChangeWorktreeUseCaseDeps {
            dir: git.repo_dir.clone(),
            announce: git.announce.clone(),
            list: worktrees,
            get_status: core.git.files.clone(),
            create: core.git.worktrees.clone(),
            delete: core.git.worktrees.clone(),
        }));
        app.manage(git::CloneRepositoryUseCase::new(
            git::CloneRepositoryUseCaseDeps {
                clone: core.git.repositories.clone(),
            },
        ));
    }

    fn register_terminals<R: Runtime>(app: &AppHandle<R>, core: &Core) {
        app.manage(terminals::ListTerminalsUseCase::new(
            terminals::ListTerminalsUseCaseDeps {
                terminals: core.repositories.terminals.clone(),
                is_open: core.shells.clone(),
            },
        ));
        app.manage(terminals::OpenTerminalUseCase::new(
            terminals::OpenTerminalUseCaseDeps {
                get_project: core.get_project.clone(),
                get_session: core.get_session.clone(),
                terminals: core.repositories.terminals.clone(),
                spawn: core.shells.clone(),
                ids: core.ids.clone(),
                clock: core.clock.clone(),
            },
        ));
        app.manage(terminals::WriteTerminalUseCase::new(
            terminals::WriteTerminalUseCaseDeps {
                write: core.shells.clone(),
            },
        ));
        app.manage(terminals::ResizeTerminalUseCase::new(
            terminals::ResizeTerminalUseCaseDeps {
                resize: core.shells.clone(),
            },
        ));
        app.manage(terminals::ReopenTerminalUseCase::new(
            terminals::ReopenTerminalUseCaseDeps {
                terminals: core.repositories.terminals.clone(),
                is_open: core.shells.clone(),
                spawn: core.shells.clone(),
            },
        ));
        app.manage(terminals::CloseTerminalUseCase::new(
            terminals::CloseTerminalUseCaseDeps {
                terminals: core.repositories.terminals.clone(),
                kill: core.shells.clone(),
            },
        ));
    }
}

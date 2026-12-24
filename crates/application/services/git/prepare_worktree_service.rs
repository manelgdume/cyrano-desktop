use crate::request::{PrepareWorktreeServiceRequest, UpdateSessionServiceRequest};
use crate::response::PrepareWorktreeServiceResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::UpdateSessionService;
use cyrano_domain::entities::{Project, Session, WorkspacePath};
use cyrano_domain::exceptions::GitError;
use cyrano_domain::ports::{CreateWorktree, CreateWorktreeInput, FileExists, HasCommits, IsRepository};
use cyrano_domain::repositories::SettingsRepository;
use cyrano_domain::value_objects::{Change, SessionChanges};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`PrepareWorktreeService`] needs.
pub struct PrepareWorktreeServiceDeps {
    pub is_repository: Arc<dyn IsRepository>,
    pub has_commits: Arc<dyn HasCommits>,
    pub create_worktree: Arc<dyn CreateWorktree>,
    /// Tells whether the worktree of a session is still there.
    pub file_exists: Arc<dyn FileExists>,
    pub settings: Arc<dyn SettingsRepository>,
    pub update_session: Arc<UpdateSessionService>,
    /// `<app data>/worktrees`.
    pub base_dir: String,
}

/// Gives each agent its own git worktree on its own branch, so parallel agents do not step on
/// each other ("One worktree per agent").
///
/// Creates the worktree on the first run, when enabled and the project is a git repo, and again
/// if its folder was deleted. If that fails the run stops and the user is told why.
pub struct PrepareWorktreeService {
    deps: PrepareWorktreeServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl PrepareWorktreeService {
    pub fn new(deps: PrepareWorktreeServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(
        &self,
        input: PrepareWorktreeServiceRequest<'a>,
    ) -> Result<PrepareWorktreeServiceResponse, DomainError> {
        let PrepareWorktreeServiceRequest {
            mut session,
            project,
            start,
        } = input;
        if let Some(branch) = self.branch_needing_worktree(&session, project).await? {
            // A fork's checkpoint wins over the branch picked when the session was created.
            let start = start.map(String::from).or_else(|| session.base_branch.clone());
            session = self
                .create_worktree_for(&session, project, &branch, start.as_deref())
                .await?;
        }
        Ok(PrepareWorktreeServiceResponse { session })
    }
}

impl PrepareWorktreeService {
    /// The branch to check out in a new worktree; `None` when the session is already in one,
    /// has no branch, worktrees are off in settings, or the project is not a git repository.
    async fn branch_needing_worktree(
        &self,
        session: &Session,
        project: &Project,
    ) -> Result<Option<String>, DomainError> {
        if let Some(path) = &session.worktree_path {
            // One deleted by hand is made again: what was committed is still on the branch.
            let missing = !self.folder_exists(path).await;
            return Ok(session.branch.clone().filter(|_| missing));
        }
        let settings = self.deps.settings.get().await?;
        let Some(branch) = session.branch.clone() else {
            return Ok(None);
        };
        // A repository without a first commit has nothing to branch from: the agent works
        // in the project folder, as in a folder without git.
        if !settings.worktree_per_agent
            || !self.is_repository(project).await
            || !self.has_commits(project).await
        {
            return Ok(None);
        }
        Ok(Some(branch))
    }

    async fn folder_exists(&self, path: &str) -> bool {
        self.deps
            .file_exists
            .execute(WorkspacePath { root: path, path })
            .await
            .unwrap_or(true)
    }

    async fn is_repository(&self, project: &Project) -> bool {
        self.deps
            .is_repository
            .execute(&project.root_path)
            .await
            .unwrap_or(false)
    }

    async fn has_commits(&self, project: &Project) -> bool {
        self.deps
            .has_commits
            .execute(&project.root_path)
            .await
            .unwrap_or(false)
    }

    /// Creates the worktree and points the session at it. If git fails the run stops: the
    /// agent must not edit the project folder instead, and then move to a worktree on the
    /// next prompt with half of its work left behind. One made again goes where it was.
    async fn create_worktree_for(
        &self,
        session: &Session,
        project: &Project,
        branch: &str,
        start: Option<&str>,
    ) -> Result<Session, DomainError> {
        let path = session
            .worktree_path
            .clone()
            .unwrap_or_else(|| Self::worktree_path(&self.deps.base_dir, session, project));
        self.deps
            .create_worktree
            .execute(CreateWorktreeInput {
                repo: &project.root_path,
                path: &path,
                branch,
                start,
            })
            .await
            .map_err(|error| {
                GitError::command_failed(format!(
                    "Could not create the agent's worktree ({error}). Fix it, or turn off \"One \
                     worktree per agent\" in Settings to let agents work in the project folder."
                ))
            })?;
        let changes = SessionChanges {
            worktree_path: Change::Set(path),
            ..SessionChanges::default()
        };
        self.deps
            .update_session
            .execute(UpdateSessionServiceRequest {
                session_id: session.id,
                changes,
            })
            .await
            .map(|response| response.session)
    }

    /// Where the session's worktree goes: `<base>/<project>-<last 8 of the session id>`.
    fn worktree_path(base_dir: &str, session: &Session, project: &Project) -> String {
        let id = session.id.as_uuid().simple().to_string();
        let slug: String = project
            .name
            .chars()
            .map(|character| {
                if character.is_ascii_alphanumeric() {
                    character.to_ascii_lowercase()
                } else {
                    '-'
                }
            })
            .collect();
        format!("{base_dir}/{}-{}", slug.trim_matches('-'), &id[id.len() - 8..])
    }
}

#[cfg(test)]
#[path = "prepare_worktree_service_tests.rs"]
mod tests;

use crate::clients::git::GitClient;
use async_trait::async_trait;
use cyrano_domain::entities::Worktree;
use cyrano_domain::exceptions::{GitError, GitResult};
use cyrano_domain::ports::{
    CreateWorktree, CreateWorktreeInput, DeleteWorktree, DeleteWorktreeInput, ListWorktrees,
};
use std::sync::Arc;

/// What [`GitWorktreesAdapter`] needs.
pub struct GitWorktreesAdapterDeps {
    pub git: Arc<GitClient>,
}

/// Worktrees: one folder per branch being worked on.
pub struct GitWorktreesAdapter {
    deps: GitWorktreesAdapterDeps,
}

impl GitWorktreesAdapter {
    pub fn new(deps: GitWorktreesAdapterDeps) -> Self {
        Self { deps }
    }

    /// Parses `git worktree list --porcelain`: blocks of `key value` lines.
    fn parse_worktrees(raw: &str) -> Vec<Worktree> {
        let mut worktrees: Vec<Worktree> = Vec::new();
        for line in raw.lines() {
            if let Some(path) = line.strip_prefix("worktree ") {
                worktrees.push(Worktree {
                    path: path.to_string(),
                    branch: None,
                    main: worktrees.is_empty(),
                });
            } else if let (Some(branch), Some(last)) =
                (line.strip_prefix("branch refs/heads/"), worktrees.last_mut())
            {
                last.branch = Some(branch.to_string());
            }
        }
        worktrees
    }
}

#[async_trait]
impl ListWorktrees for GitWorktreesAdapter {
    async fn execute(&self, dir: &str) -> GitResult<Vec<Worktree>> {
        let raw = self
            .deps
            .git
            .run(dir, &["worktree", "list", "--porcelain"])
            .await?;
        Ok(Self::parse_worktrees(&raw))
    }
}

#[async_trait]
impl CreateWorktree for GitWorktreesAdapter {
    async fn execute<'a>(&self, input: CreateWorktreeInput<'a>) -> GitResult<()> {
        let CreateWorktreeInput {
            repo,
            path,
            branch,
            start,
        } = input;
        if tokio::fs::metadata(path).await.is_err() {
            // One deleted by hand: git still has it noted and would refuse to make it again.
            let _ = self
                .deps
                .git
                .run(repo, &["worktree", "remove", "--force", path])
                .await;
        }
        if self.deps.git.has_branch(repo, branch).await {
            self.deps
                .git
                .run_quiet(repo, &["worktree", "add", path, branch])
                .await
        } else {
            // `--no-track`: starting from `origin/x` must not make the agent's branch push there.
            let mut args = vec!["worktree", "add", "--no-track", "-b", branch, path];
            args.extend(start);
            self.deps.git.run_quiet(repo, &args).await
        }
    }
}

#[async_trait]
impl DeleteWorktree for GitWorktreesAdapter {
    async fn execute<'a>(&self, input: DeleteWorktreeInput<'a>) -> GitResult<()> {
        let DeleteWorktreeInput { repo, path, force } = input;
        if !force {
            return self.deps.git.run_quiet(repo, &["worktree", "remove", path]).await;
        }
        let removed = self
            .deps
            .git
            .run(repo, &["worktree", "remove", "--force", path])
            .await;
        if removed.is_err() {
            // Already gone or no longer registered: drop the folder and git's record of it.
            if tokio::fs::metadata(path).await.is_ok() {
                tokio::fs::remove_dir_all(path)
                    .await
                    .map_err(|e| GitError::command_failed(format!("could not remove {path}: {e}")))?;
            }
            self.deps.git.run(repo, &["worktree", "prune"]).await?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "git_worktrees_adapter_tests.rs"]
mod tests;

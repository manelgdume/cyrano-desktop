use crate::clients::git::GitClient;
use async_trait::async_trait;
use cyrano_domain::exceptions::GitResult;
use cyrano_domain::ports::{CloneRepository, CloneRepositoryInput, HasCommits, IsRepository};
use std::sync::Arc;

/// What [`GitRepositoriesAdapter`] needs.
pub struct GitRepositoriesAdapterDeps {
    pub git: Arc<GitClient>,
}

/// Repositories as a whole.
pub struct GitRepositoriesAdapter {
    deps: GitRepositoriesAdapterDeps,
}

impl GitRepositoriesAdapter {
    pub fn new(deps: GitRepositoriesAdapterDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl IsRepository for GitRepositoriesAdapter {
    async fn execute(&self, dir: &str) -> GitResult<bool> {
        let inside = self
            .deps
            .git
            .run(dir, &["rev-parse", "--is-inside-work-tree"])
            .await;
        Ok(inside.is_ok_and(|said| said.trim() == "true"))
    }
}

#[async_trait]
impl HasCommits for GitRepositoriesAdapter {
    async fn execute(&self, dir: &str) -> GitResult<bool> {
        Ok(self.deps.git.resolve_commit(dir, "HEAD").await.is_some())
    }
}

#[async_trait]
impl CloneRepository for GitRepositoriesAdapter {
    async fn execute<'a>(&self, input: CloneRepositoryInput<'a>) -> GitResult<()> {
        let CloneRepositoryInput { url, parent, folder } = input;
        self.deps
            .git
            .run_quiet(parent, &["clone", "-q", "--", url, folder])
            .await
    }
}

#[cfg(test)]
#[path = "git_repositories_adapter_tests.rs"]
mod tests;

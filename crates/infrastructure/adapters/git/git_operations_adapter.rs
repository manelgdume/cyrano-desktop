use crate::clients::git::GitClient;
use async_trait::async_trait;
use cyrano_domain::exceptions::{GitError, GitResult};
use cyrano_domain::ports::{
    AbortOperation, AbortOperationInput, ContinueOperation, ContinueOperationInput, MergeBranch,
    MergeBranchInput, PullBranch, PullBranchInput, PullFrom, PullFromInput, RebaseBranch, RebaseBranchInput,
};
use std::sync::Arc;

/// What [`GitOperationsAdapter`] needs.
pub struct GitOperationsAdapterDeps {
    pub git: Arc<GitClient>,
}

/// Merges, rebases and pulls: what can stop half way at a conflict.
pub struct GitOperationsAdapter {
    deps: GitOperationsAdapterDeps,
}

impl GitOperationsAdapter {
    pub fn new(deps: GitOperationsAdapterDeps) -> Self {
        Self { deps }
    }

    /// Runs what can stop at a conflict, and says how to go on when it does.
    async fn run_resumable(&self, dir: &str, args: &[&str]) -> GitResult<()> {
        let Err(error) = self.deps.git.run(dir, args).await else {
            return Ok(());
        };
        if self.deps.git.has_conflicts(dir).await? {
            return Err(GitError::command_failed(
                "it stopped at a conflict. Resolve the files marked with !, stage them and \
                 continue, or abort to go back",
            ));
        }
        Err(error)
    }

    async fn pull_args(&self, dir: &str) -> Vec<&'static str> {
        let mut args = vec!["pull", "-q", "--autostash", "--no-edit"];
        // Git refuses to choose between merging and rebasing for the user; merging is what it
        // did before it asked.
        let chosen =
            |key: &'static str| async move { self.deps.git.run(dir, &["config", key]).await.is_ok() };
        if !chosen("pull.rebase").await && !chosen("pull.ff").await {
            args.push("--no-rebase");
        }
        args
    }
}

#[async_trait]
impl PullBranch for GitOperationsAdapter {
    async fn execute<'a>(&self, input: PullBranchInput<'a>) -> GitResult<()> {
        let PullBranchInput { dir, rebase } = input;
        let args = if rebase {
            vec!["pull", "-q", "--rebase", "--autostash"]
        } else {
            self.pull_args(dir).await
        };
        self.run_resumable(dir, &args).await
    }
}

#[async_trait]
impl PullFrom for GitOperationsAdapter {
    async fn execute<'a>(&self, input: PullFromInput<'a>) -> GitResult<()> {
        let PullFromInput { dir, branch } = input;
        let (remote, name) = self.deps.git.split_remote(dir, branch).await?;
        let mut args = self.pull_args(dir).await;
        args.extend([remote.as_str(), name.as_str()]);
        self.run_resumable(dir, &args).await
    }
}

#[async_trait]
impl MergeBranch for GitOperationsAdapter {
    async fn execute<'a>(&self, input: MergeBranchInput<'a>) -> GitResult<()> {
        self.run_resumable(input.dir, &["merge", "--no-edit", input.branch])
            .await
    }
}

#[async_trait]
impl RebaseBranch for GitOperationsAdapter {
    async fn execute<'a>(&self, input: RebaseBranchInput<'a>) -> GitResult<()> {
        self.run_resumable(input.dir, &["rebase", "--autostash", input.onto])
            .await
    }
}

#[async_trait]
impl ContinueOperation for GitOperationsAdapter {
    async fn execute<'a>(&self, input: ContinueOperationInput<'a>) -> GitResult<()> {
        let ContinueOperationInput { dir, operation } = input;
        if self.deps.git.has_conflicts(dir).await? {
            return Err(GitError::command_failed(
                "some files still have conflicts. Resolve the ones marked with ! and stage them first",
            ));
        }
        self.run_resumable(dir, &[operation.command(), "--continue"])
            .await
    }
}

#[async_trait]
impl AbortOperation for GitOperationsAdapter {
    async fn execute<'a>(&self, input: AbortOperationInput<'a>) -> GitResult<()> {
        self.deps
            .git
            .run_quiet(input.dir, &[input.operation.command(), "--abort"])
            .await
    }
}

#[cfg(test)]
#[path = "git_operations_adapter_tests.rs"]
mod tests;

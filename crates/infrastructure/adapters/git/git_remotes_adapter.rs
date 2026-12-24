use crate::clients::git::{GitClient, UrlCredentials};
use async_trait::async_trait;
use cyrano_domain::entities::Remote;
use cyrano_domain::exceptions::{GitError, GitResult};
use cyrano_domain::ports::{
    CreateRemote, CreateRemoteInput, DeleteRemote, DeleteRemoteBranch, DeleteRemoteBranchInput,
    DeleteRemoteInput, FetchRemote, FetchRemoteInput, ListRemotes, PushToRemote, PushToRemoteInput,
};
use cyrano_domain::value_objects::FetchScope;
use std::sync::Arc;

/// What [`GitRemotesAdapter`] needs.
pub struct GitRemotesAdapterDeps {
    pub git: Arc<GitClient>,
}

/// Remotes and their branches.
pub struct GitRemotesAdapter {
    deps: GitRemotesAdapterDeps,
}

impl GitRemotesAdapter {
    pub fn new(deps: GitRemotesAdapterDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl ListRemotes for GitRemotesAdapter {
    async fn execute(&self, dir: &str) -> GitResult<Vec<Remote>> {
        let mut remotes = Vec::new();
        for name in self.deps.git.remote_names(dir).await? {
            let url = self
                .deps
                .git
                .run(dir, &["config", &format!("remote.{name}.url")])
                .await
                .unwrap_or_default();
            remotes.push(Remote {
                url: UrlCredentials::mask(url.trim()),
                name,
            });
        }
        Ok(remotes)
    }
}

#[async_trait]
impl CreateRemote for GitRemotesAdapter {
    async fn execute<'a>(&self, input: CreateRemoteInput<'a>) -> GitResult<()> {
        self.deps
            .git
            .run_quiet(input.dir, &["remote", "add", input.name, input.url])
            .await
    }
}

#[async_trait]
impl DeleteRemote for GitRemotesAdapter {
    async fn execute<'a>(&self, input: DeleteRemoteInput<'a>) -> GitResult<()> {
        self.deps
            .git
            .run_quiet(input.dir, &["remote", "remove", input.name])
            .await
    }
}

#[async_trait]
impl FetchRemote for GitRemotesAdapter {
    async fn execute<'a>(&self, input: FetchRemoteInput<'a>) -> GitResult<()> {
        let FetchRemoteInput { dir, scope } = input;
        let remote = self.deps.git.required_remote(dir).await?;
        match scope {
            FetchScope::Upstream => self.deps.git.run_quiet(dir, &["fetch", "-q", &remote]).await,
            FetchScope::Pruned => {
                self.deps
                    .git
                    .run_quiet(dir, &["fetch", "-q", "--prune", &remote])
                    .await
            }
            FetchScope::All => self.deps.git.run_quiet(dir, &["fetch", "-q", "--all"]).await,
            FetchScope::Remote(name) => self.deps.git.run_quiet(dir, &["fetch", "-q", name]).await,
        }
    }
}

#[async_trait]
impl PushToRemote for GitRemotesAdapter {
    async fn execute<'a>(&self, input: PushToRemoteInput<'a>) -> GitResult<()> {
        let PushToRemoteInput { dir, remote } = input;
        let status = self.deps.git.status(dir).await?;
        let branch = status
            .branch
            .ok_or_else(|| GitError::command_failed("cannot push a detached HEAD"))?;
        let mut args = vec!["push", "-q"];
        if status.upstream.is_none() {
            args.push("-u");
        }
        args.extend([remote, branch.as_str()]);
        self.deps.git.run_quiet(dir, &args).await
    }
}

#[async_trait]
impl DeleteRemoteBranch for GitRemotesAdapter {
    async fn execute<'a>(&self, input: DeleteRemoteBranchInput<'a>) -> GitResult<()> {
        let DeleteRemoteBranchInput { dir, branch } = input;
        let (remote, name) = self.deps.git.split_remote(dir, branch).await?;
        let reference = format!("refs/heads/{name}");
        self.deps
            .git
            .run_quiet(dir, &["push", "-q", &remote, "--delete", &reference])
            .await
    }
}

#[cfg(test)]
#[path = "git_remotes_adapter_tests.rs"]
mod tests;

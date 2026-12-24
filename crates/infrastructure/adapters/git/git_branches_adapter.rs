use crate::clients::git::GitClient;
use async_trait::async_trait;
use cyrano_domain::entities::Branch;
use cyrano_domain::exceptions::{GitError, GitResult};
use cyrano_domain::ports::{
    CreateBranch, CreateBranchInput, DeleteBranch, DeleteBranchInput, DeleteMergedBranch,
    DeleteMergedBranchInput, ForcePushBranch, GetDefaultBranch, ListBranches, PushBranch, RenameBranch,
    RenameBranchInput, SwitchBranch, SwitchBranchInput,
};
use cyrano_domain::value_objects::Deletion;
use std::sync::Arc;

/// What [`GitBranchesAdapter`] needs.
pub struct GitBranchesAdapterDeps {
    pub git: Arc<GitClient>,
}

/// Branches: the local ones, and pushing them.
pub struct GitBranchesAdapter {
    deps: GitBranchesAdapterDeps,
}

impl GitBranchesAdapter {
    pub fn new(deps: GitBranchesAdapterDeps) -> Self {
        Self { deps }
    }

    async fn push(&self, dir: &str, flags: &[&str]) -> GitResult<()> {
        let status = self.deps.git.status(dir).await?;
        let mut args = vec!["push", "-q"];
        args.extend(flags);
        if status.upstream.is_some() {
            self.deps.git.run_quiet(dir, &args).await
        } else {
            let branch = status
                .branch
                .ok_or_else(|| GitError::command_failed("cannot push a detached HEAD"))?;
            let remote = self.deps.git.default_remote(dir).await?.ok_or_else(|| {
                GitError::command_failed(
                    "This repository has no remote to push to. Add one with \
                     `git remote add origin <url>`, then push again.",
                )
            })?;
            args.extend(["-u", &remote, &branch]);
            self.deps.git.run_quiet(dir, &args).await
        }
    }

    /// A line with a mark for the checked-out branch and then its reference. `origin/HEAD` is
    /// only another name for a branch.
    fn parse_branch(line: &str) -> Option<Branch> {
        let (mark, reference) = line.split_at_checked(1)?;
        let (name, remote) = match reference.strip_prefix("refs/heads/") {
            Some(local) => (local, false),
            None => (reference.strip_prefix("refs/remotes/")?, true),
        };
        (!name.is_empty() && !name.ends_with("/HEAD")).then(|| Branch {
            name: name.to_string(),
            current: mark == "*",
            remote,
        })
    }
}

#[async_trait]
impl ListBranches for GitBranchesAdapter {
    /// The checked-out one first, then local ones, then remote-tracking ones, each by latest commit.
    async fn execute(&self, dir: &str) -> GitResult<Vec<Branch>> {
        let raw = self
            .deps
            .git
            .run(
                dir,
                &[
                    "for-each-ref",
                    "--sort=-committerdate",
                    "--format=%(HEAD)%(refname)",
                    "refs/heads",
                    "refs/remotes",
                ],
            )
            .await?;
        let mut branches: Vec<Branch> = raw.lines().filter_map(Self::parse_branch).collect();
        branches.sort_by_key(|branch| (!branch.current, branch.remote));
        Ok(branches)
    }
}

#[async_trait]
impl GetDefaultBranch for GitBranchesAdapter {
    async fn execute(&self, dir: &str) -> GitResult<String> {
        let remote_head = ["symbolic-ref", "--short", "refs/remotes/origin/HEAD"];
        if let Ok(branch) = self.deps.git.run(dir, &remote_head).await {
            return Ok(branch.trim().trim_start_matches("origin/").to_string());
        }
        let only_master =
            !self.deps.git.has_branch(dir, "main").await && self.deps.git.has_branch(dir, "master").await;
        Ok(if only_master { "master" } else { "main" }.to_string())
    }
}

#[async_trait]
impl CreateBranch for GitBranchesAdapter {
    async fn execute<'a>(&self, input: CreateBranchInput<'a>) -> GitResult<()> {
        let CreateBranchInput {
            dir,
            branch,
            track,
            start,
        } = input;
        let mut args = vec!["switch", "-q", "-c", branch];
        if let Some(remote) = track {
            args.extend(["--track", remote]);
        } else if let Some(start) = start {
            args.extend(["--no-track", start]);
        }
        self.deps.git.run_quiet(dir, &args).await
    }
}

#[async_trait]
impl SwitchBranch for GitBranchesAdapter {
    async fn execute<'a>(&self, input: SwitchBranchInput<'a>) -> GitResult<()> {
        self.deps
            .git
            .run_quiet(input.dir, &["switch", "-q", input.branch])
            .await
    }
}

#[async_trait]
impl RenameBranch for GitBranchesAdapter {
    async fn execute<'a>(&self, input: RenameBranchInput<'a>) -> GitResult<()> {
        self.deps
            .git
            .run_quiet(input.dir, &["branch", "-m", input.name])
            .await
    }
}

#[async_trait]
impl DeleteBranch for GitBranchesAdapter {
    async fn execute<'a>(&self, input: DeleteBranchInput<'a>) -> GitResult<Deletion> {
        let DeleteBranchInput { dir, branch, force } = input;
        let flag = if force { "-D" } else { "-d" };
        match self.deps.git.run(dir, &["branch", flag, branch]).await {
            Ok(_) => Ok(Deletion::Done),
            Err(error) if !force && error.to_string().contains("not fully merged") => Ok(Deletion::Kept),
            Err(error) => Err(error),
        }
    }
}

#[async_trait]
impl DeleteMergedBranch for GitBranchesAdapter {
    async fn execute<'a>(&self, input: DeleteMergedBranchInput<'a>) -> GitResult<()> {
        self.deps
            .git
            .run_quiet(input.repo, &["branch", "-d", input.branch])
            .await
    }
}

#[async_trait]
impl PushBranch for GitBranchesAdapter {
    async fn execute(&self, dir: &str) -> GitResult<()> {
        self.push(dir, &[]).await
    }
}

#[async_trait]
impl ForcePushBranch for GitBranchesAdapter {
    /// `--force-if-includes` too: a fetch alone would make the lease accept commits that
    /// were never looked at.
    async fn execute(&self, dir: &str) -> GitResult<()> {
        self.push(dir, &["--force-with-lease", "--force-if-includes"])
            .await
    }
}

#[cfg(test)]
#[path = "git_branches_adapter_tests.rs"]
mod tests;

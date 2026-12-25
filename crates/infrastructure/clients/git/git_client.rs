//! Git, through its command line.

use super::git_output_log::GitOutputLog;
use super::git_status_parser::GitStatusParser;
use crate::clients::process::CommandLine;
use cyrano_domain::entities::{GitRecord, RepoStatus};
use cyrano_domain::exceptions::{GitError, GitResult};
use cyrano_domain::value_objects::{ChangeKind, RepoOperation};
use std::collections::HashMap;
use std::path::Path;
use std::time::Instant;

/// Runs `git` and answers what more than one adapter asks of a repository.
pub struct GitClient {
    git: CommandLine,
    log: GitOutputLog,
}

impl Default for GitClient {
    fn default() -> Self {
        Self {
            git: CommandLine::new("git"),
            log: GitOutputLog::default(),
        }
    }
}

impl GitClient {
    pub fn new() -> Self {
        Self::default()
    }

    /// The commands that changed something, oldest first.
    pub(crate) fn records(&self) -> Vec<GitRecord> {
        self.log.list()
    }

    /// Runs a command and gives what it said.
    pub(crate) async fn run(&self, dir: &str, args: &[&str]) -> GitResult<String> {
        let started = Instant::now();
        let output = self.git.run(dir, args, &[]).await?;
        self.log.record(dir, args, &output, started.elapsed());
        output.into_text(&Self::name_of(args))
    }

    /// Like [`Self::run`], when only success matters.
    pub(crate) async fn run_quiet(&self, dir: &str, args: &[&str]) -> GitResult<()> {
        self.run(dir, args).await.map(|_| ())
    }

    /// Like [`Self::run`], with extra environment variables. It stays out of the records.
    pub(crate) async fn run_env(&self, dir: &str, args: &[&str], env: &[(&str, &str)]) -> GitResult<String> {
        let output = self.git.run(dir, args, env).await?;
        output.into_text(&Self::name_of(args))
    }

    fn name_of(args: &[&str]) -> String {
        format!("git {}", args.first().unwrap_or(&""))
    }

    /// File content at a revision (`HEAD:path`, `:path` for the index); `None` if absent.
    pub(crate) async fn file_at(&self, dir: &str, revision: &str) -> GitResult<Option<Vec<u8>>> {
        let output = self.git.run(dir, &["show", revision], &[]).await?;
        Ok(output.ok.then_some(output.stdout))
    }

    /// The commit `name` stands for, if there is one.
    pub(crate) async fn resolve_commit(&self, dir: &str, name: &str) -> Option<String> {
        let commit = format!("{name}^{{commit}}");
        let id = self
            .run(dir, &["rev-parse", "--verify", "--quiet", &commit])
            .await;
        id.ok().map(|id| id.trim().to_string())
    }

    /// The full name of a local (`main`) or remote-tracking (`origin/main`) branch, which no tag
    /// of the same name can be taken for.
    pub(crate) async fn branch_reference(&self, dir: &str, name: &str) -> GitResult<String> {
        for reference in [format!("refs/heads/{name}"), format!("refs/remotes/{name}")] {
            if self.resolve_commit(dir, &reference).await.is_some() {
                return Ok(reference);
            }
        }
        Err(GitError::command_failed(format!("there is no branch `{name}`")))
    }

    pub(crate) async fn has_branch(&self, dir: &str, name: &str) -> bool {
        let reference = format!("refs/heads/{name}");
        self.run(dir, &["rev-parse", "--verify", "--quiet", &reference])
            .await
            .is_ok()
    }

    /// The branch, what changed in the working tree and what waits to be finished.
    pub(crate) async fn status(&self, dir: &str) -> GitResult<RepoStatus> {
        let mut status = GitStatusParser::parse(&self.raw_status(dir).await?);
        let (staged, unstaged, operation) = tokio::join!(
            self.count_lines(dir, &["--cached"]),
            self.count_lines(dir, &[]),
            self.operation(dir)
        );
        status.operation = operation;
        for change in &mut status.changes {
            let lines = if change.staged { &staged } else { &unstaged };
            if let Some((added, removed)) = lines.get(&change.path) {
                change.added = *added;
                change.removed = *removed;
            } else if change.kind == ChangeKind::Untracked {
                if let Ok(text) = tokio::fs::read_to_string(Path::new(dir).join(&change.path)).await {
                    change.added = text.lines().count() as u32;
                }
            }
        }
        Ok(status)
    }

    pub(crate) async fn has_conflicts(&self, dir: &str) -> GitResult<bool> {
        let changes = self.status(dir).await?.changes;
        Ok(changes.iter().any(|change| change.kind == ChangeKind::Conflicted))
    }

    /// The name that each of these files had, for the ones staged as renamed.
    pub(crate) async fn names_before(&self, dir: &str, paths: &[String]) -> GitResult<Vec<String>> {
        let status = self.raw_status(dir).await?;
        Ok(GitStatusParser::staged_renames(&status)
            .into_iter()
            .filter(|(path, _)| paths.iter().any(|asked| asked == path))
            .map(|(_, original)| original.to_string())
            .collect())
    }

    async fn raw_status(&self, dir: &str) -> GitResult<String> {
        let args = [
            "status",
            "--porcelain=v2",
            "--branch",
            "-z",
            "--untracked-files=all",
        ];
        self.run(dir, &args).await
    }

    /// Lines added and removed in each file of a `git diff`.
    async fn count_lines(&self, dir: &str, flags: &[&str]) -> HashMap<String, (u32, u32)> {
        let mut args = vec!["diff", "--numstat", "--no-renames"];
        args.extend(flags);
        let Ok(diff) = self.run(dir, &args).await else {
            return HashMap::new();
        };
        diff.lines()
            .filter_map(|line| {
                let mut parts = line.splitn(3, '\t');
                let added = parts.next()?.parse().unwrap_or(0);
                let removed = parts.next()?.parse().unwrap_or(0);
                Some((parts.next()?.to_string(), (added, removed)))
            })
            .collect()
    }

    /// What waits to be finished or aborted, from the files git leaves while it does.
    async fn operation(&self, dir: &str) -> Option<RepoOperation> {
        // A rebase comes first: the other files can be left inside one.
        const FILES: [(&str, RepoOperation); 5] = [
            ("rebase-merge", RepoOperation::Rebase),
            ("rebase-apply", RepoOperation::Rebase),
            ("MERGE_HEAD", RepoOperation::Merge),
            ("CHERRY_PICK_HEAD", RepoOperation::CherryPick),
            ("REVERT_HEAD", RepoOperation::Revert),
        ];
        let mut args = vec!["rev-parse"];
        for (file, _) in FILES {
            args.extend(["--git-path", file]);
        }
        let paths = self.run(dir, &args).await.ok()?;
        paths
            .lines()
            .zip(FILES)
            .find(|(path, _)| Path::new(dir).join(path).exists())
            .map(|(_, (_, operation))| operation)
    }

    pub(crate) async fn remote_names(&self, dir: &str) -> GitResult<Vec<String>> {
        let names = self.run(dir, &["remote"]).await?;
        Ok(names
            .lines()
            .map(|name| name.trim().to_string())
            .filter(|name| !name.is_empty())
            .collect())
    }

    /// The remote the branch follows, else `origin`, else the first one there is.
    pub(crate) async fn default_remote(&self, dir: &str) -> GitResult<Option<String>> {
        let names = self.remote_names(dir).await?;
        if let Ok(branch) = self.run(dir, &["symbolic-ref", "--short", "HEAD"]).await {
            let key = format!("branch.{}.remote", branch.trim());
            if let Ok(remote) = self.run(dir, &["config", &key]).await {
                if let Some(name) = names.iter().find(|n| *n == remote.trim()) {
                    return Ok(Some(name.clone()));
                }
            }
        }
        let origin = names.iter().find(|n| *n == "origin").cloned();
        Ok(origin.or_else(|| names.into_iter().next()))
    }

    /// Like [`Self::default_remote`], for what can not go on without one.
    pub(crate) async fn required_remote(&self, dir: &str) -> GitResult<String> {
        self.default_remote(dir).await?.ok_or_else(|| {
            GitError::command_failed(
                "This repository has no remote. Add one with `git remote add origin <url>`.",
            )
        })
    }

    /// `origin/x` as its remote and its branch there. A remote's name can have slashes too.
    pub(crate) async fn split_remote(&self, dir: &str, branch: &str) -> GitResult<(String, String)> {
        let names = self.remote_names(dir).await?;
        names
            .into_iter()
            .filter_map(|remote| {
                let name = branch
                    .strip_prefix(remote.as_str())?
                    .strip_prefix('/')?
                    .to_string();
                Some((remote, name))
            })
            .max_by_key(|(remote, _)| remote.len())
            .ok_or_else(|| GitError::command_failed(format!("{branch} is not a branch of a remote")))
    }
}

#[cfg(test)]
#[path = "git_client_tests.rs"]
mod tests;

use crate::clients::git::GitClient;
use async_trait::async_trait;
use cyrano_domain::entities::Commit;
use cyrano_domain::exceptions::{GitError, GitResult};
use cyrano_domain::ports::{
    AmendCommit, AmendCommitInput, CreateCommit, CreateCommitInput, GetCommitLog, GetCommitLogInput,
    UndoCommit,
};
use std::sync::Arc;
use time::OffsetDateTime;

/// What [`GitCommitsAdapter`] needs.
pub struct GitCommitsAdapterDeps {
    pub git: Arc<GitClient>,
}

/// Commits: making, amending and undoing them, and the log.
pub struct GitCommitsAdapter {
    deps: GitCommitsAdapterDeps,
}

impl GitCommitsAdapter {
    pub fn new(deps: GitCommitsAdapterDeps) -> Self {
        Self { deps }
    }

    /// The commit HEAD is on.
    async fn head_commit(&self, dir: &str) -> GitResult<Commit> {
        self.log(dir, 1, &["HEAD"])
            .await?
            .into_iter()
            .next()
            .ok_or_else(|| GitError::command_failed("commit not found after committing"))
    }

    /// The latest commits reachable from `from`.
    async fn log(&self, dir: &str, limit: usize, from: &[&str]) -> GitResult<Vec<Commit>> {
        if self.deps.git.resolve_commit(dir, "HEAD").await.is_none() {
            return Ok(Vec::new()); // no commits yet
        }
        let count = format!("-{limit}");
        let mut args = vec![
            "log",
            &count,
            "--date-order",
            "--format=%H%x1f%P%x1f%an%x1f%at%x1f%D%x1f%s%x1e",
        ];
        args.extend(from);
        let raw = self.deps.git.run(dir, &args).await?;
        Ok(raw.split('\u{1e}').filter_map(Self::parse_commit).collect())
    }

    /// Parses one record of `git log`: the fields of [`Self::log`]'s format.
    fn parse_commit(record: &str) -> Option<Commit> {
        let fields: Vec<&str> = record.trim_start_matches('\n').split('\u{1f}').collect();
        if fields.len() < 6 {
            return None;
        }
        Some(Commit {
            id: fields[0].into(),
            parents: fields[1].split_whitespace().map(String::from).collect(),
            author: fields[2].into(),
            time: OffsetDateTime::from_unix_timestamp(fields[3].parse().unwrap_or(0))
                .unwrap_or(OffsetDateTime::UNIX_EPOCH),
            refs: fields[4]
                .split(", ")
                .filter(|name| !name.is_empty())
                .map(|name| name.trim_start_matches("HEAD -> ").to_string())
                .collect(),
            summary: fields[5].into(),
        })
    }
}

#[async_trait]
impl CreateCommit for GitCommitsAdapter {
    async fn execute<'a>(&self, input: CreateCommitInput<'a>) -> GitResult<Commit> {
        let CreateCommitInput {
            dir,
            message,
            signoff,
        } = input;
        let mut args = vec!["commit", "-q", "-m", message];
        if signoff {
            args.push("--signoff");
        }
        self.deps.git.run(dir, &args).await?;
        self.head_commit(dir).await
    }
}

#[async_trait]
impl AmendCommit for GitCommitsAdapter {
    async fn execute<'a>(&self, input: AmendCommitInput<'a>) -> GitResult<Commit> {
        let AmendCommitInput { dir, message } = input;
        let mut args = vec!["commit", "-q", "--amend"];
        match message {
            Some(message) => args.extend(["-m", message]),
            None => args.push("--no-edit"),
        }
        self.deps.git.run(dir, &args).await?;
        self.head_commit(dir).await
    }
}

#[async_trait]
impl UndoCommit for GitCommitsAdapter {
    async fn execute(&self, dir: &str) -> GitResult<String> {
        if self.deps.git.resolve_commit(dir, "HEAD^2").await.is_some() {
            return Err(GitError::command_failed(
                "the last commit is a merge, which can't be undone from here",
            ));
        }
        if self.deps.git.resolve_commit(dir, "HEAD^").await.is_none() {
            return Err(GitError::command_failed(
                "there is no earlier commit to go back to",
            ));
        }
        let message = self.deps.git.run(dir, &["log", "-1", "--format=%B"]).await?;
        self.deps
            .git
            .run(dir, &["reset", "-q", "--soft", "HEAD^"])
            .await?;
        Ok(message.trim().to_string())
    }
}

#[async_trait]
impl GetCommitLog for GitCommitsAdapter {
    async fn execute<'a>(&self, input: GetCommitLogInput<'a>) -> GitResult<Vec<Commit>> {
        let GetCommitLogInput { dir, limit } = input;
        self.log(dir, limit, &["HEAD", "--branches", "--remotes"]).await
    }
}

#[cfg(test)]
#[path = "git_commits_adapter_tests.rs"]
mod tests;

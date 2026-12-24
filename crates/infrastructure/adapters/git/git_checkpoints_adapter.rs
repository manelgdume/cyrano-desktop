use crate::clients::git::GitClient;
use async_trait::async_trait;
use cyrano_domain::exceptions::{GitError, GitResult};
use cyrano_domain::ports::{
    DeleteCheckpoints, DeleteCheckpointsInput, HasCheckpoint, HasCheckpointInput, ListCheckpointChanges,
    ListCheckpointChangesInput, ListCheckpoints, ListCheckpointsInput, RestoreCheckpoint,
    RestoreCheckpointFiles, RestoreCheckpointFilesInput, RestoreCheckpointInput, SaveCheckpoint,
    SaveCheckpointInput,
};
use cyrano_domain::value_objects::CheckpointName;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A private index in the repository's git dir, removed when dropped.
struct ScratchIndex(PathBuf);

impl Drop for ScratchIndex {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// What [`GitCheckpointsAdapter`] needs.
pub struct GitCheckpointsAdapterDeps {
    pub git: Arc<GitClient>,
}

/// Checkpoints: commits under `refs/cyrano/checkpoints/`, built with a private index so the
/// user's index, working tree and HEAD are never touched.
pub struct GitCheckpointsAdapter {
    deps: GitCheckpointsAdapterDeps,
}

impl GitCheckpointsAdapter {
    /// Who checkpoint commits are by, so they work without `user.name` configured.
    const AUTHOR: [(&str, &str); 4] = [
        ("GIT_AUTHOR_NAME", "Cyrano"),
        ("GIT_AUTHOR_EMAIL", "checkpoints@cyrano.local"),
        ("GIT_COMMITTER_NAME", "Cyrano"),
        ("GIT_COMMITTER_EMAIL", "checkpoints@cyrano.local"),
    ];

    /// Files named in one command: more could be longer than Windows takes.
    const PATHS_PER_COMMAND: usize = 100;

    pub fn new(deps: GitCheckpointsAdapterDeps) -> Self {
        Self { deps }
    }

    /// The reference of the checkpoints whose name starts like this.
    fn reference(name: &str) -> String {
        format!("{}{name}", CheckpointName::REF_PREFIX)
    }

    /// The top of the working tree `dir` is in.
    async fn top_level(&self, dir: &str) -> GitResult<String> {
        Ok(self
            .deps
            .git
            .run(dir, &["rev-parse", "--show-toplevel"])
            .await?
            .trim()
            .to_string())
    }

    async fn scratch_index(&self, top: &str) -> GitResult<ScratchIndex> {
        let name = format!("cyrano-index-{}", uuid::Uuid::now_v7().simple());
        let path = self
            .deps
            .git
            .run(top, &["rev-parse", "--git-path", &name])
            .await?;
        Ok(ScratchIndex(Path::new(top).join(path.trim())))
    }

    /// Tree object of every file in the working tree (tracked, and untracked but not ignored).
    async fn working_tree(&self, top: &str) -> GitResult<String> {
        let index = self.scratch_index(top).await?;
        let index_path = index.0.to_string_lossy().to_string();
        let env = [("GIT_INDEX_FILE", index_path.as_str())];
        if self.deps.git.resolve_commit(top, "HEAD").await.is_some() {
            self.deps.git.run_env(top, &["read-tree", "HEAD"], &env).await?;
        }
        // Byte for byte: no line-ending conversion on the way in.
        self.deps
            .git
            .run_env(top, &["-c", "core.autocrlf=false", "add", "-A", "--", "."], &env)
            .await?;
        Ok(self
            .deps
            .git
            .run_env(top, &["write-tree"], &env)
            .await?
            .trim()
            .to_string())
    }

    /// Files that exist now but not at the checkpoint go away.
    async fn delete_files_created_since(&self, top: &str, commit: &str) -> GitResult<()> {
        let now = self.working_tree(top).await?;
        for path in self.diff(top, &["--diff-filter=A", commit, &now]).await? {
            Self::delete_file(top, &path).await?;
        }
        Ok(())
    }

    /// The files a `git diff` names.
    async fn diff(&self, top: &str, args: &[&str]) -> GitResult<Vec<String>> {
        let args = [&["diff", "--name-only", "--no-renames", "-z"], args].concat();
        Ok(Self::paths(&self.deps.git.run(top, &args).await?))
    }

    /// The paths of an output with `-z`.
    fn paths(output: &str) -> Vec<String> {
        output
            .split('\0')
            .filter(|path| !path.is_empty())
            .map(String::from)
            .collect()
    }

    /// One that is already gone is fine.
    async fn delete_file(top: &str, path: &str) -> GitResult<()> {
        match tokio::fs::remove_file(Path::new(top).join(path)).await {
            Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(GitError::command_failed(
                format!("could not delete {path}: {error}"),
            )),
            _ => Ok(()),
        }
    }

    /// Runs a command that ends in paths, taken as they are, on all of these.
    async fn run_on(&self, top: &str, args: &[&str], paths: &[&str], env: &[(&str, &str)]) -> GitResult<()> {
        for some in paths.chunks(Self::PATHS_PER_COMMAND) {
            let args = [&["--literal-pathspecs"], args, &["--"], some].concat();
            self.deps.git.run_env(top, &args, env).await?;
        }
        Ok(())
    }

    /// Those files of the checkpoint get their content back.
    async fn check_out(&self, top: &str, commit: &str, paths: &[&str]) -> GitResult<()> {
        let index = self.scratch_index(top).await?;
        let index_path = index.0.to_string_lossy().to_string();
        let env = [("GIT_INDEX_FILE", index_path.as_str())];
        self.deps.git.run_env(top, &["read-tree", commit], &env).await?;
        // No line-ending conversion on the way out either: see `working_tree`.
        let args = ["-c", "core.autocrlf=false", "checkout-index", "-f"];
        self.run_on(top, &args, paths, &env).await
    }

    /// Every file of the checkpoint gets its content back.
    async fn check_out_files(&self, top: &str, commit: &str) -> GitResult<()> {
        let index = self.scratch_index(top).await?;
        let index_path = index.0.to_string_lossy().to_string();
        let env = [("GIT_INDEX_FILE", index_path.as_str())];
        self.deps.git.run_env(top, &["read-tree", commit], &env).await?;
        // No line-ending conversion on the way out either: see `working_tree`.
        self.deps
            .git
            .run_env(
                top,
                &["-c", "core.autocrlf=false", "checkout-index", "-a", "-f"],
                &env,
            )
            .await?;
        Ok(())
    }
}

#[async_trait]
impl SaveCheckpoint for GitCheckpointsAdapter {
    async fn execute<'a>(&self, input: SaveCheckpointInput<'a>) -> GitResult<()> {
        let SaveCheckpointInput { dir, name } = input;
        let top = self.top_level(dir).await?;
        let reference = Self::reference(name);
        if self.deps.git.resolve_commit(&top, &reference).await.is_some() {
            return Ok(());
        }
        let tree = self.working_tree(&top).await?;
        let mut args = vec!["commit-tree", tree.as_str(), "-m", "Cyrano checkpoint"];
        let head = self.deps.git.resolve_commit(&top, "HEAD").await;
        if let Some(head) = &head {
            args.extend(["-p", head.as_str()]);
        }
        let commit = self.deps.git.run_env(&top, &args, &Self::AUTHOR).await?;
        self.deps
            .git
            .run_quiet(&top, &["update-ref", &reference, commit.trim()])
            .await
    }
}

#[async_trait]
impl RestoreCheckpoint for GitCheckpointsAdapter {
    async fn execute<'a>(&self, input: RestoreCheckpointInput<'a>) -> GitResult<bool> {
        let RestoreCheckpointInput { dir, name } = input;
        let top = self.top_level(dir).await?;
        let Some(commit) = self.deps.git.resolve_commit(&top, &Self::reference(name)).await else {
            return Ok(false);
        };
        self.delete_files_created_since(&top, &commit).await?;
        self.check_out_files(&top, &commit).await?;
        // Nothing stays staged from after the checkpoint.
        if self.deps.git.resolve_commit(&top, "HEAD").await.is_some() {
            self.deps.git.run(&top, &["reset", "-q"]).await?;
        }
        Ok(true)
    }
}

#[async_trait]
impl RestoreCheckpointFiles for GitCheckpointsAdapter {
    async fn execute<'a>(&self, input: RestoreCheckpointFilesInput<'a>) -> GitResult<()> {
        let RestoreCheckpointFilesInput { dir, name, paths } = input;
        let top = self.top_level(dir).await?;
        let commit = Self::reference(name);
        let tree = ["ls-tree", "-r", "--name-only", "--full-tree", "-z", &commit];
        let saved: HashSet<_> = Self::paths(&self.deps.git.run(&top, &tree).await?)
            .into_iter()
            .collect();
        let paths: Vec<_> = paths.iter().map(String::as_str).collect();
        let (kept, created): (Vec<&str>, Vec<&str>) = paths.iter().partition(|path| saved.contains(**path));
        for path in created {
            Self::delete_file(&top, path).await?;
        }
        self.check_out(&top, &commit, &kept).await?;
        // Nothing of theirs stays staged from after the checkpoint.
        if self.deps.git.resolve_commit(&top, "HEAD").await.is_some() {
            self.run_on(&top, &["reset", "-q"], &paths, &[]).await?;
        }
        Ok(())
    }
}

#[async_trait]
impl ListCheckpoints for GitCheckpointsAdapter {
    async fn execute<'a>(&self, input: ListCheckpointsInput<'a>) -> GitResult<Vec<String>> {
        let ListCheckpointsInput { dir, prefix } = input;
        if self.top_level(dir).await.is_err() {
            return Ok(Vec::new());
        }
        let pattern = Self::reference(prefix);
        let args = ["for-each-ref", "--format=%(refname)", &pattern];
        let refs = self.deps.git.run(dir, &args).await?;
        Ok(refs
            .lines()
            .filter_map(|reference| reference.strip_prefix(CheckpointName::REF_PREFIX))
            .map(String::from)
            .collect())
    }
}

#[async_trait]
impl ListCheckpointChanges for GitCheckpointsAdapter {
    async fn execute<'a>(&self, input: ListCheckpointChangesInput<'a>) -> GitResult<Vec<String>> {
        let ListCheckpointChangesInput { dir, from, to } = input;
        let top = self.top_level(dir).await?;
        let to = match to {
            Some(name) => Self::reference(name),
            None => self.working_tree(&top).await?,
        };
        self.diff(&top, &[&Self::reference(from), &to]).await
    }
}

#[async_trait]
impl HasCheckpoint for GitCheckpointsAdapter {
    async fn execute<'a>(&self, input: HasCheckpointInput<'a>) -> GitResult<bool> {
        let HasCheckpointInput { dir, name } = input;
        let reference = Self::reference(name);
        Ok(self.deps.git.resolve_commit(dir, &reference).await.is_some())
    }
}

#[async_trait]
impl DeleteCheckpoints for GitCheckpointsAdapter {
    async fn execute<'a>(&self, input: DeleteCheckpointsInput<'a>) -> GitResult<()> {
        let DeleteCheckpointsInput { dir, prefix } = input;
        let refs = self
            .deps
            .git
            .run(
                dir,
                &["for-each-ref", "--format=%(refname)", &Self::reference(prefix)],
            )
            .await?;
        for reference in refs.lines().filter(|r| !r.is_empty()) {
            self.deps.git.run(dir, &["update-ref", "-d", reference]).await?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "git_checkpoints_adapter_tests.rs"]
mod tests;

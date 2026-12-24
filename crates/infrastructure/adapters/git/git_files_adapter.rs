use crate::clients::git::GitClient;
use async_trait::async_trait;
use cyrano_domain::entities::{FileVersions, GitPaths, RepoStatus};
use cyrano_domain::exceptions::GitResult;
use cyrano_domain::ports::{
    DiscardFiles, GetFileVersions, GetFileVersionsInput, GetRepoStatus, StageFiles, UnstageFiles,
};
use cyrano_domain::value_objects::ChangeKind;
use std::path::Path;
use std::sync::Arc;

/// What [`GitFilesAdapter`] needs.
pub struct GitFilesAdapterDeps {
    pub git: Arc<GitClient>,
}

/// The files of the working tree: what changed in them, and staging it.
pub struct GitFilesAdapter {
    deps: GitFilesAdapterDeps,
}

impl GitFilesAdapter {
    pub fn new(deps: GitFilesAdapterDeps) -> Self {
        Self { deps }
    }

    fn is_binary(content: &[u8]) -> bool {
        content.iter().take(8000).any(|byte| *byte == 0)
    }

    fn text(content: Option<Vec<u8>>) -> Option<String> {
        let content = content.filter(|content| !Self::is_binary(content))?;
        Some(String::from_utf8_lossy(&content).into_owned())
    }
}

#[async_trait]
impl GetRepoStatus for GitFilesAdapter {
    async fn execute(&self, dir: &str) -> GitResult<RepoStatus> {
        self.deps.git.status(dir).await
    }
}

#[async_trait]
impl GetFileVersions for GitFilesAdapter {
    async fn execute<'a>(&self, input: GetFileVersionsInput<'a>) -> GitResult<FileVersions> {
        let GetFileVersionsInput { dir, path } = input;
        let git = &self.deps.git;
        let head = git.file_at(dir, &format!("HEAD:{path}")).await?;
        let index = match git.file_at(dir, &format!(":{path}")).await? {
            // In a conflict the index has no single version: ours is the one to compare with.
            None => git.file_at(dir, &format!(":2:{path}")).await?,
            index => index,
        };
        let worktree = tokio::fs::read(Path::new(dir).join(path)).await.ok();
        let binary = [&head, &index, &worktree]
            .into_iter()
            .flatten()
            .any(|content| Self::is_binary(content));
        Ok(FileVersions {
            binary,
            head: Self::text(head),
            index: Self::text(index),
            worktree: Self::text(worktree),
        })
    }
}

#[async_trait]
impl StageFiles for GitFilesAdapter {
    async fn execute<'a>(&self, files: GitPaths<'a>) -> GitResult<()> {
        let mut args = vec!["add", "-A", "--"];
        args.extend(files.paths.iter().map(String::as_str));
        self.deps.git.run_quiet(files.dir, &args).await
    }
}

#[async_trait]
impl UnstageFiles for GitFilesAdapter {
    async fn execute<'a>(&self, files: GitPaths<'a>) -> GitResult<()> {
        let GitPaths { dir, paths } = files;
        // Both sides of a rename are unstaged, or the old name would stay staged as deleted.
        let names_before = self.deps.git.names_before(dir, paths).await?;
        let mut args = if self.deps.git.resolve_commit(dir, "HEAD").await.is_some() {
            vec!["restore", "--staged", "--"]
        } else {
            vec!["rm", "--cached", "-r", "-q", "--"]
        };
        args.extend(paths.iter().chain(&names_before).map(String::as_str));
        self.deps.git.run_quiet(dir, &args).await
    }
}

#[async_trait]
impl DiscardFiles for GitFilesAdapter {
    async fn execute<'a>(&self, files: GitPaths<'a>) -> GitResult<()> {
        let GitPaths { dir, paths } = files;
        let changes = self.deps.git.status(dir).await?.changes;
        let is_untracked = |path: &&str| {
            changes
                .iter()
                .any(|change| change.path == **path && change.kind == ChangeKind::Untracked)
        };
        let (untracked, tracked): (Vec<&str>, Vec<&str>) =
            paths.iter().map(String::as_str).partition(is_untracked);
        // Tracked files go back to the index; untracked ones are removed.
        for (command, paths) in [
            (["restore", "--worktree", "--"].as_slice(), tracked),
            (["clean", "-f", "-q", "--"].as_slice(), untracked),
        ] {
            if !paths.is_empty() {
                self.deps.git.run(dir, &[command, &paths].concat()).await?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "git_files_adapter_tests.rs"]
mod tests;

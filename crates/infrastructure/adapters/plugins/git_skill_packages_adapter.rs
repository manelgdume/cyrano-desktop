use super::skill_folders::SkillFolders;
use crate::clients::git::GitClient;
use async_trait::async_trait;
use cyrano_domain::entities::SkillPackage;
use cyrano_domain::exceptions::{PluginError, PluginResult};
use cyrano_domain::ports::ReadSkillPackages;
use cyrano_domain::value_objects::SkillSource;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use uuid::Uuid;

/// What [`GitSkillPackagesAdapter`] needs.
pub struct GitSkillPackagesAdapterDeps {
    pub git: Arc<GitClient>,
}

/// The skills of a repository, which is cloned for a moment, or of a folder of this computer.
pub struct GitSkillPackagesAdapter {
    deps: GitSkillPackagesAdapterDeps,
}

/// Where a repository is cloned, deleted when it is not needed anymore.
struct CloneFolder(PathBuf);

impl CloneFolder {
    fn new() -> Self {
        Self(std::env::temp_dir().join(format!("cyrano-skills-{}", Uuid::now_v7())))
    }
}

impl Drop for CloneFolder {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.0) {
            tracing::warn!("could not delete {}: {error}", self.0.display());
        }
    }
}

impl GitSkillPackagesAdapter {
    /// For a repository that is not of skills and is huge, or a server that does not answer.
    const MAX_WAIT: Duration = Duration::from_secs(120);
    /// Nothing can be asked, not even in a window, and large files stay out.
    const ENVIRONMENT: [(&str, &str); 2] = [("GCM_INTERACTIVE", "never"), ("GIT_LFS_SKIP_SMUDGE", "1")];

    pub fn new(deps: GitSkillPackagesAdapterDeps) -> Self {
        Self { deps }
    }

    /// Only the last commit.
    async fn clone(&self, url: &str, branch: Option<&str>, folder: &Path) -> PluginResult<()> {
        std::fs::create_dir_all(folder).map_err(PluginError::skills_unavailable)?;
        let dir = folder.to_string_lossy();
        // Links could lead out of the folder, and scripts go as their author wrote them.
        let settings = [
            "-c",
            "core.symlinks=false",
            "-c",
            "core.autocrlf=false",
            "-c",
            "core.longpaths=true",
        ];
        let mut args = vec!["clone", "--quiet", "--depth", "1", "--no-tags"];
        args.extend(settings);
        if let Some(branch) = branch {
            args.extend(["--branch", branch]);
        }
        args.extend(["--", url, "."]);
        let clone = self.deps.git.run_env(&dir, &args, &Self::ENVIRONMENT);
        tokio::time::timeout(Self::MAX_WAIT, clone)
            .await
            .map_err(|_| PluginError::skills_unavailable(format!("{url} takes too long to download")))?
            .map_err(|error| PluginError::skills_unavailable(format!("could not download {url}: {error}")))?;
        Ok(())
    }

    /// Reads the disk from a thread that may wait for it.
    async fn find(root: PathBuf, name: &str, path: &str) -> PluginResult<Vec<SkillPackage>> {
        let folders = SkillFolders::new(root, name);
        let path = path.to_string();
        tokio::task::spawn_blocking(move || folders.find(&path))
            .await
            .map_err(PluginError::skills_unavailable)?
    }

    /// The last part of a path or an address.
    fn name_of(source: &str) -> &str {
        let name = source.rsplit(['/', ':']).next().unwrap_or(source);
        name.trim_end_matches(".git")
    }
}

#[async_trait]
impl ReadSkillPackages for GitSkillPackagesAdapter {
    async fn execute(&self, source: &SkillSource) -> PluginResult<Vec<SkillPackage>> {
        match source {
            SkillSource::Folder(folder) => Self::find(folder.into(), Self::name_of(folder), "").await,
            SkillSource::Repository { url, branch, path } => {
                let folder = CloneFolder::new();
                self.clone(url, branch.as_deref(), &folder.0).await?;
                Self::find(folder.0.clone(), Self::name_of(url), path).await
            }
        }
    }
}

#[cfg(test)]
#[path = "git_skill_packages_adapter_tests.rs"]
mod tests;

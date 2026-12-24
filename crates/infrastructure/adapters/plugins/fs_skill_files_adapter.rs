use async_trait::async_trait;
use cyrano_domain::entities::{PluginId, SkillFile};
use cyrano_domain::exceptions::{PluginError, PluginResult};
use cyrano_domain::ports::{DeleteSkillFiles, LocateSkillFiles, ReadSkillFile, SaveSkillFiles};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// What [`FsSkillFilesAdapter`] needs.
pub struct FsSkillFilesAdapterDeps {
    /// Where the skills are kept.
    pub folder: PathBuf,
}

/// The files that came with the skills, each skill in a folder with its id.
pub struct FsSkillFilesAdapter {
    deps: FsSkillFilesAdapterDeps,
}

impl FsSkillFilesAdapter {
    pub fn new(deps: FsSkillFilesAdapterDeps) -> Self {
        Self { deps }
    }

    fn folder_of(&self, id: PluginId) -> PathBuf {
        self.deps.folder.join(id.to_string())
    }

    /// Works on the disk from a thread that may wait for it.
    async fn on_disk<T: Send + 'static>(
        work: impl FnOnce() -> std::io::Result<T> + Send + 'static,
    ) -> PluginResult<T> {
        tokio::task::spawn_blocking(work)
            .await
            .map_err(PluginError::skills_unavailable)?
            .map_err(PluginError::skills_unavailable)
    }

    fn write(folder: &Path, files: &[SkillFile]) -> std::io::Result<()> {
        for file in files {
            let path = folder.join(&file.path);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&path, &file.bytes)?;
            #[cfg(unix)]
            if file.bytes.starts_with(b"#!") {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))?;
            }
        }
        Ok(())
    }

    fn delete(folder: &Path) -> std::io::Result<()> {
        match std::fs::remove_dir_all(folder) {
            Err(error) if error.kind() != ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }
}

#[async_trait]
impl SaveSkillFiles for FsSkillFilesAdapter {
    async fn execute(&self, id: PluginId, files: &[SkillFile]) -> PluginResult<()> {
        let folder = self.folder_of(id);
        let files = files.to_vec();
        Self::on_disk(move || {
            // The ones it had stay until all the new ones are written.
            let next = folder.with_extension("new");
            Self::delete(&next)?;
            Self::write(&next, &files)?;
            Self::delete(&folder)?;
            if files.is_empty() {
                return Ok(());
            }
            std::fs::rename(&next, &folder)
        })
        .await
    }
}

#[async_trait]
impl ReadSkillFile for FsSkillFilesAdapter {
    async fn execute(&self, id: PluginId, path: &str) -> PluginResult<String> {
        let file = self.folder_of(id).join(path);
        let bytes = Self::on_disk(move || std::fs::read(file)).await?;
        String::from_utf8(bytes)
            .map_err(|_| PluginError::skills_unavailable(format!("{path} is not a text file")))
    }
}

#[async_trait]
impl DeleteSkillFiles for FsSkillFilesAdapter {
    async fn execute(&self, id: PluginId) -> PluginResult<()> {
        let folder = self.folder_of(id);
        Self::on_disk(move || Self::delete(&folder)).await
    }
}

impl LocateSkillFiles for FsSkillFilesAdapter {
    fn execute(&self, id: PluginId) -> String {
        self.folder_of(id).to_string_lossy().replace('\\', "/")
    }
}

#[cfg(test)]
#[path = "fs_skill_files_adapter_tests.rs"]
mod tests;

use cyrano_domain::entities::{SkillFile, SkillPackage};
use cyrano_domain::exceptions::{PluginError, PluginResult};
use cyrano_domain::request::ReadSkillTextServiceRequest;
use cyrano_domain::services::ReadSkillTextService;
use std::fs::DirEntry;
use std::path::{Path, PathBuf};

/// Looks for the folders of skills, those with a `SKILL.md`, inside another one.
pub(super) struct SkillFolders {
    root: PathBuf,
    /// The name of the root when it is a skill itself and does not say its own.
    name: String,
}

/// What the files of one skill may add up to.
#[derive(Default)]
struct Size {
    files: usize,
    bytes: u64,
}

impl SkillFolders {
    const SKILL_FILE: &str = "SKILL.md";
    /// How far below the root a skill may be.
    const MAX_DEPTH: usize = 6;
    const MAX_FILES: usize = 500;
    const MAX_BYTES: u64 = 20 * 1024 * 1024;

    pub(super) fn new(root: PathBuf, name: &str) -> Self {
        Self {
            root,
            name: name.into(),
        }
    }

    /// The skills in `path`, a folder from the root, by where they are. One that is too large is
    /// left out, and only an error when there are no others.
    pub(super) fn find(&self, path: &str) -> PluginResult<Vec<SkillPackage>> {
        let start = self.root.join(path);
        if !start.is_dir() {
            let folder = if path.is_empty() { self.name.as_str() } else { path };
            return Err(PluginError::skills_unavailable(format!(
                "there is no folder {folder}"
            )));
        }
        let mut folders = Vec::new();
        self.collect(&start, 0, &mut folders)?;
        folders.sort();
        let mut skills = Vec::new();
        let mut too_large = None;
        for folder in &folders {
            match self.package(folder) {
                Ok(skill) => skills.push(skill),
                Err(error) => {
                    tracing::warn!("a skill was left out: {error}");
                    too_large = Some(error);
                }
            }
        }
        if !skills.is_empty() {
            return Ok(skills);
        }
        Err(too_large.unwrap_or_else(|| {
            PluginError::skills_unavailable("there are no skills there: folders with a SKILL.md")
        }))
    }

    /// A skill has no others inside.
    fn collect(&self, folder: &Path, depth: usize, found: &mut Vec<PathBuf>) -> PluginResult<()> {
        if folder.join(Self::SKILL_FILE).is_file() {
            found.push(folder.into());
            return Ok(());
        }
        if depth == Self::MAX_DEPTH {
            return Ok(());
        }
        for entry in Self::entries(folder)? {
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                self.collect(&entry.path(), depth + 1, found)?;
            }
        }
        Ok(())
    }

    /// What there is in a folder, without what is not of its author. Links are neither files
    /// nor folders, so one never leads out of here.
    fn entries(folder: &Path) -> PluginResult<Vec<DirEntry>> {
        let entries = std::fs::read_dir(folder).map_err(|error| Self::failure(folder, &error))?;
        let is_foreign = |entry: &DirEntry| {
            let name = entry.file_name();
            [".git", "node_modules", "__pycache__", ".DS_Store"]
                .iter()
                .any(|skipped| name == *skipped)
        };
        Ok(entries.flatten().filter(|entry| !is_foreign(entry)).collect())
    }

    fn package(&self, folder: &Path) -> PluginResult<SkillPackage> {
        let mut files = Vec::new();
        self.read_files(folder, folder, &mut Size::default(), &mut files)?;
        files.sort_by(|one: &SkillFile, other| one.path.cmp(&other.path));
        let text = Self::read(&folder.join(Self::SKILL_FILE))?;
        let path = Self::path_from(&self.root, folder);
        let skill = ReadSkillTextService::new().execute(ReadSkillTextServiceRequest {
            text: &String::from_utf8_lossy(&text),
            folder: path
                .rsplit('/')
                .next()
                .filter(|name| !name.is_empty())
                .unwrap_or(&self.name),
        });
        Ok(SkillPackage {
            path,
            name: skill.name,
            description: skill.description,
            content: skill.content,
            files,
        })
    }

    fn read_files(
        &self,
        skill: &Path,
        folder: &Path,
        size: &mut Size,
        files: &mut Vec<SkillFile>,
    ) -> PluginResult<()> {
        for entry in Self::entries(folder)? {
            let file = entry.path();
            let meta = entry.metadata().map_err(|error| Self::failure(&file, &error))?;
            if meta.is_dir() {
                self.read_files(skill, &file, size, files)?;
                continue;
            }
            let path = Self::path_from(skill, &file);
            if !meta.is_file() || path == Self::SKILL_FILE {
                continue;
            }
            size.files += 1;
            size.bytes += meta.len();
            if size.files > Self::MAX_FILES || size.bytes > Self::MAX_BYTES {
                let name = Self::path_from(&self.root, skill);
                return Err(PluginError::skills_unavailable(format!(
                    "the skill in {name} is too large: more than 500 files or 20 MB"
                )));
            }
            let bytes = Self::read(&file)?;
            files.push(SkillFile { path, bytes });
        }
        Ok(())
    }

    fn read(file: &Path) -> PluginResult<Vec<u8>> {
        std::fs::read(file).map_err(|error| Self::failure(file, &error))
    }

    fn failure(path: &Path, error: &std::io::Error) -> PluginError {
        PluginError::skills_unavailable(format!("{}: {error}", path.display()))
    }

    fn path_from(folder: &Path, path: &Path) -> String {
        path.strip_prefix(folder)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/")
    }
}

#[cfg(test)]
#[path = "skill_folders_tests.rs"]
mod tests;

use cyrano_domain::exceptions::{WorkspaceError, WorkspaceResult};
use ignore::WalkBuilder;
use std::path::{Component, Path, PathBuf};

/// The folder the agent works in, which no path leads out of.
pub(super) struct WorkspaceFolder {
    root: PathBuf,
}

impl WorkspaceFolder {
    pub(super) fn new(root: &str) -> Self {
        Self { root: root.into() }
    }

    /// `path` with its `.` and `..` resolved, if it stays inside (through symlinks too).
    /// Every file operation uses the path this returns, so what is checked is what is touched:
    /// on macOS and Linux, `new/../../x` would otherwise pass the check (`new` does not exist yet)
    /// and land outside once `new` is created.
    pub(super) fn resolve(&self, path: &Path) -> WorkspaceResult<PathBuf> {
        let path = Self::without_dots(path);
        let root = Self::real(&self.root)?;
        // For a new file, check its nearest existing ancestor.
        let nearest = path.ancestors().find(|ancestor| ancestor.exists());
        if Self::real(nearest.unwrap_or(&path))?.starts_with(&root) {
            Ok(path)
        } else {
            Err(WorkspaceError::io(format!(
                "{} is outside the workspace",
                path.display()
            )))
        }
    }

    /// Every file that git does not ignore, with its path from here.
    pub(super) fn files(&self) -> impl Iterator<Item = (String, ignore::DirEntry)> + '_ {
        WalkBuilder::new(&self.root)
            .hidden(false)
            .git_ignore(true)
            .git_global(true)
            .git_exclude(true)
            .require_git(false)
            .filter_entry(|entry| entry.file_name() != ".git")
            .build()
            .flatten()
            .filter(|entry| entry.file_type().is_some_and(|kind| kind.is_file()))
            .map(|entry| (self.path_from_here(entry.path()), entry))
    }

    fn path_from_here(&self, path: &Path) -> String {
        path.strip_prefix(&self.root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/")
    }

    /// Worked out on the text alone.
    fn without_dots(path: &Path) -> PathBuf {
        let mut resolved = PathBuf::new();
        for component in path.components() {
            match component {
                Component::CurDir => {}
                Component::ParentDir => {
                    resolved.pop();
                }
                other => resolved.push(other),
            }
        }
        resolved
    }

    /// Where it really is, without the `\\?\` prefix Windows adds.
    fn real(path: &Path) -> WorkspaceResult<PathBuf> {
        let real = std::fs::canonicalize(path)
            .map_err(|error| WorkspaceError::io(format!("{}: {error}", path.display())))?;
        let text = real.to_string_lossy();
        Ok(match text.strip_prefix(r"\\?\") {
            Some(rest) if !rest.starts_with("UNC") => PathBuf::from(rest),
            _ => real,
        })
    }
}

#[cfg(test)]
#[path = "workspace_folder_tests.rs"]
mod tests;

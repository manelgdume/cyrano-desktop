use super::workspace_folder::WorkspaceFolder;
use async_trait::async_trait;
use cyrano_domain::entities::{DirEntry, GrepMatch, WorkspacePath};
use cyrano_domain::exceptions::{WorkspaceError, WorkspaceResult};
use cyrano_domain::ports::{
    FileExists, GlobFiles, GlobFilesInput, GrepFiles, GrepFilesInput, ListDirectory, ReadBinaryFile,
    ReadFile, WriteFile, WriteFileInput,
};
use globset::{Glob, GlobMatcher};
use regex::Regex;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};

/// The files of a project, on disk. Searches leave out what git ignores.
#[derive(Default)]
pub struct FsFilesAdapter;

impl FsFilesAdapter {
    const MAX_FILE_BYTES: u64 = 5 * 1024 * 1024;
    /// A zero byte in this many first ones makes a file binary.
    const BINARY_CHECK_BYTES: usize = 8000;
    /// The most characters shown of a line that matches.
    const MAX_LINE_CHARS: usize = 300;

    pub fn new() -> Self {
        Self
    }

    /// Works on the disk from a thread that may wait for it.
    async fn on_disk<T: Send + 'static>(
        work: impl FnOnce() -> WorkspaceResult<T> + Send + 'static,
    ) -> WorkspaceResult<T> {
        tokio::task::spawn_blocking(work)
            .await
            .map_err(WorkspaceError::io)?
    }

    /// The error of one file, which it names.
    fn failure(path: &Path, reason: impl std::fmt::Display) -> WorkspaceError {
        WorkspaceError::io(format!("{}: {reason}", path.display()))
    }

    fn read_bytes(path: &Path) -> WorkspaceResult<Vec<u8>> {
        let refused = |reason: &str| Err(WorkspaceError::io(format!("{} {reason}", path.display())));
        let meta = std::fs::metadata(path).map_err(|error| Self::failure(path, error))?;
        if meta.is_dir() {
            return refused("is a directory");
        }
        if meta.len() > Self::MAX_FILE_BYTES {
            return refused("is larger than 5 MB");
        }
        std::fs::read(path).map_err(|error| Self::failure(path, error))
    }

    fn read_text(path: &Path) -> WorkspaceResult<String> {
        let bytes = Self::read_bytes(path)?;
        if bytes.iter().take(Self::BINARY_CHECK_BYTES).any(|byte| *byte == 0) {
            return Err(WorkspaceError::io(format!("{} is a binary file", path.display())));
        }
        Ok(String::from_utf8_lossy(&bytes).into_owned())
    }

    fn glob_matcher(pattern: &str) -> WorkspaceResult<GlobMatcher> {
        let pattern = pattern.trim_start_matches("./");
        // A bare `*.rs` matches at any depth, like most tools.
        let pattern = if pattern.contains('/') {
            pattern.to_string()
        } else {
            format!("**/{pattern}")
        };
        Glob::new(&pattern)
            .map(|glob| glob.compile_matcher())
            .map_err(|error| WorkspaceError::io(format!("invalid glob: {error}")))
    }

    /// The lines that match, numbered from 1. None in a file that is too large, and none after
    /// the first line that is not UTF-8.
    fn matching_lines<'a>(
        entry: &ignore::DirEntry,
        pattern: &'a Regex,
    ) -> impl Iterator<Item = (u64, String)> + 'a {
        let small = entry
            .metadata()
            .is_ok_and(|meta| meta.len() <= Self::MAX_FILE_BYTES);
        let file = small.then(|| File::open(entry.path()).ok()).flatten();
        file.into_iter()
            .flat_map(|file| BufReader::new(file).lines().map_while(Result::ok))
            .zip(1..)
            .filter(|(line, _)| pattern.is_match(line))
            .map(|(line, number)| (number, line))
    }
}

#[async_trait]
impl ReadFile for FsFilesAdapter {
    async fn execute<'a>(&self, file: WorkspacePath<'a>) -> WorkspaceResult<String> {
        let (folder, path) = (WorkspaceFolder::new(file.root), PathBuf::from(file.path));
        Self::on_disk(move || Self::read_text(&folder.resolve(&path)?)).await
    }
}

#[async_trait]
impl ReadBinaryFile for FsFilesAdapter {
    async fn execute<'a>(&self, file: WorkspacePath<'a>) -> WorkspaceResult<Vec<u8>> {
        let (folder, path) = (WorkspaceFolder::new(file.root), PathBuf::from(file.path));
        Self::on_disk(move || Self::read_bytes(&folder.resolve(&path)?)).await
    }
}

#[async_trait]
impl WriteFile for FsFilesAdapter {
    async fn execute<'a>(&self, input: WriteFileInput<'a>) -> WorkspaceResult<()> {
        let (folder, path) = (WorkspaceFolder::new(input.root), PathBuf::from(input.path));
        let content = input.content.to_string();
        Self::on_disk(move || {
            let path = folder.resolve(&path)?;
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).map_err(WorkspaceError::io)?;
            }
            std::fs::write(&path, content).map_err(|error| Self::failure(&path, error))
        })
        .await
    }
}

#[async_trait]
impl FileExists for FsFilesAdapter {
    async fn execute<'a>(&self, file: WorkspacePath<'a>) -> WorkspaceResult<bool> {
        let path = WorkspaceFolder::new(file.root).resolve(Path::new(file.path))?;
        Ok(path.exists())
    }
}

#[async_trait]
impl ListDirectory for FsFilesAdapter {
    async fn execute<'a>(&self, dir: WorkspacePath<'a>) -> WorkspaceResult<Vec<DirEntry>> {
        let (folder, path) = (WorkspaceFolder::new(dir.root), PathBuf::from(dir.path));
        Self::on_disk(move || {
            let path = folder.resolve(&path)?;
            let mut entries = Vec::new();
            for entry in std::fs::read_dir(&path).map_err(|error| Self::failure(&path, error))? {
                let entry = entry.map_err(WorkspaceError::io)?;
                let meta = entry.metadata().map_err(WorkspaceError::io)?;
                let name = entry.file_name().to_string_lossy().into_owned();
                if name != ".git" {
                    entries.push(DirEntry {
                        name,
                        is_dir: meta.is_dir(),
                        size: meta.len(),
                    });
                }
            }
            Ok(entries)
        })
        .await
    }
}

#[async_trait]
impl GlobFiles for FsFilesAdapter {
    async fn execute<'a>(&self, input: GlobFilesInput<'a>) -> WorkspaceResult<Vec<String>> {
        let folder = WorkspaceFolder::new(input.root);
        let matcher = Self::glob_matcher(input.pattern)?;
        let limit = input.limit;
        Self::on_disk(move || {
            let mut paths: Vec<String> = folder
                .files()
                .map(|(path, _)| path)
                .filter(|path| matcher.is_match(path))
                .take(limit)
                .collect();
            paths.sort();
            Ok(paths)
        })
        .await
    }
}

#[async_trait]
impl GrepFiles for FsFilesAdapter {
    async fn execute<'a>(&self, input: GrepFilesInput<'a>) -> WorkspaceResult<Vec<GrepMatch>> {
        let folder = WorkspaceFolder::new(input.root);
        let pattern = Regex::new(input.pattern)
            .map_err(|error| WorkspaceError::io(format!("invalid regex: {error}")))?;
        let include = input.include.map(Self::glob_matcher).transpose()?;
        let limit = input.limit;
        Self::on_disk(move || {
            let included = |path: &str| include.as_ref().is_none_or(|include| include.is_match(path));
            let matches = folder
                .files()
                .filter(|(path, _)| included(path))
                .flat_map(|(path, entry)| {
                    Self::matching_lines(&entry, &pattern).map(move |(line, text)| GrepMatch {
                        path: path.clone(),
                        line,
                        text: text.chars().take(Self::MAX_LINE_CHARS).collect(),
                    })
                })
                .take(limit)
                .collect();
            Ok(matches)
        })
        .await
    }
}

#[cfg(test)]
#[path = "fs_files_adapter_tests.rs"]
mod tests;

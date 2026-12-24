use crate::exceptions::PluginError;
use std::fmt;
use std::path::Path;

/// Where skills are brought from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SkillSource {
    /// A folder of this computer.
    Folder(String),
    Repository {
        url: String,
        /// The one it opens on when it is not said.
        branch: Option<String>,
        /// The folder to look in, from the root of the repository; empty for all of it.
        path: String,
    },
}

impl SkillSource {
    const GITHUB: &str = "https://github.com/";

    /// Reads what the user gives: a folder, `owner/repository`, a page of GitHub or a git address.
    pub fn parse(text: &str) -> Result<Self, PluginError> {
        let text = text.trim().trim_end_matches(['/', '\\']);
        if Path::new(text).is_absolute() {
            return Ok(Self::Folder(text.replace('\\', "/")));
        }
        let github = text
            .strip_prefix(Self::GITHUB)
            .or_else(|| text.strip_prefix("github.com/"));
        let source = match github {
            Some(page) => Self::on_github(page),
            None if text.starts_with("https://") || text.starts_with("git@") => Some(Self::Repository {
                url: text.into(),
                branch: None,
                path: String::new(),
            }),
            None => Self::on_github(text),
        };
        source.ok_or_else(|| PluginError::InvalidValue {
            field: "skill.source",
            reason: "must be a GitHub repository, a git address or a folder".into(),
        })
    }

    /// `owner/repository`, with a folder after it or as GitHub writes one: `tree/<branch>/<folder>`.
    fn on_github(page: &str) -> Option<Self> {
        let mut parts: Vec<&str> = page.split('/').collect();
        let is_name = |part: &&str| {
            let plain = |letter: char| letter.is_ascii_alphanumeric() || "-_.".contains(letter);
            !part.is_empty() && !part.starts_with('.') && !part.starts_with('-') && part.chars().all(plain)
        };
        if parts.len() < 2 || !parts[..2].iter().all(is_name) || parts.contains(&"..") {
            return None;
        }
        let folder = parts.split_off(2);
        let (branch, mut folder) = match folder.as_slice() {
            ["tree" | "blob", branch, folder @ ..] => (Some(branch.to_string()), folder.to_vec()),
            _ => (None, folder),
        };
        if folder.last() == Some(&"SKILL.md") {
            folder.pop();
        }
        if branch.as_ref().is_some_and(|branch| branch.starts_with('-')) {
            return None;
        }
        Some(Self::Repository {
            url: format!(
                "{}{}/{}",
                Self::GITHUB,
                parts[0],
                parts[1].trim_end_matches(".git")
            ),
            branch,
            path: folder.join("/"),
        })
    }

    /// What tells apart the skill in `path`: the same source again, `#` and the path.
    pub fn id_of(&self, path: &str) -> String {
        format!("{self}#{path}")
    }
}

impl fmt::Display for SkillSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Folder(folder) => f.write_str(folder),
            // Nearly always the one it opens on: with it and without it the skill is the same.
            Self::Repository {
                url,
                branch: Some(branch),
                ..
            } if !["main", "master"].contains(&branch.as_str()) => write!(f, "{url}/tree/{branch}"),
            Self::Repository { url, .. } => f.write_str(url),
        }
    }
}

#[cfg(test)]
#[path = "skill_source_tests.rs"]
mod tests;

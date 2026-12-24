/// Where a repository is cloned from: a URL, `user@host:path`, or a folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryUrl(String);

impl RepositoryUrl {
    /// The trimmed address, or `None` when it is blank, git could read it as an option, or it
    /// names no folder to clone into.
    pub fn parse(url: &str) -> Option<Self> {
        let url = url.trim();
        let valid = !url.starts_with('-') && !url.chars().any(char::is_control);
        let parsed = Self(url.to_string());
        (valid && !matches!(parsed.folder_name(), "" | "." | "..")).then_some(parsed)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The folder git clones it into: its last part, without `.git`.
    pub fn folder_name(&self) -> &str {
        let path = self.0.trim_end_matches(['/', '\\']);
        let last = path.rsplit(['/', '\\', ':']).next().unwrap_or_default();
        last.strip_suffix(".git").unwrap_or(last)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_folder_after_the_repository() {
        for (url, folder) in [
            ("https://github.com/acme/shop.git", "shop"),
            (" https://github.com/acme/shop/ ", "shop"),
            ("git@github.com:acme/shop.git", "shop"),
            ("git@host:shop", "shop"),
            ("C:\\code\\shop", "shop"),
        ] {
            assert_eq!(RepositoryUrl::parse(url).unwrap().folder_name(), folder, "{url}");
        }
    }

    #[test]
    fn refuses_what_is_not_a_repository() {
        for url in ["", "  ", "--upload-pack=x", "https://host/..", ".git"] {
            assert!(RepositoryUrl::parse(url).is_none(), "{url:?}");
        }
    }
}

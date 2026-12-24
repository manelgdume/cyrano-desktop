/// A branch a worktree can start from (`main`, `origin/feature`): a name git takes as a
/// branch and cannot read as an option.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchName(String);

impl BranchName {
    /// Characters git refuses in a ref name (`git check-ref-format`).
    const FORBIDDEN: &'static str = "~^:?*[\\";

    /// The trimmed name, or `None` when it is blank or not a branch name.
    pub fn parse(name: &str) -> Option<Self> {
        let name = name.trim();
        let invalid = name.is_empty()
            || name.starts_with(['-', '/', '.'])
            || name.ends_with(['/', '.'])
            || name.ends_with(".lock")
            || name.contains("..")
            || name.contains("//")
            || name.contains("@{")
            || name
                .chars()
                .any(|c| c.is_whitespace() || c.is_control() || Self::FORBIDDEN.contains(c));
        (!invalid).then(|| Self(name.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    pub fn into_string(self) -> String {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_local_and_remote_branches_without_the_spaces_around() {
        for (name, expected) in [
            ("main", "main"),
            ("release/2.0", "release/2.0"),
            ("origin/feature-x", "origin/feature-x"),
            (" develop ", "develop"),
        ] {
            let branch = BranchName::parse(name).unwrap_or_else(|| panic!("{name} is a branch"));
            assert_eq!(branch.as_str(), expected, "{name:?}");
        }
    }

    #[test]
    fn refuses_what_git_could_misread() {
        for name in [
            "",
            "  ",
            "--upload-pack=x",
            "a..b",
            "has space",
            "x:y",
            "a~1",
            "HEAD@{1}",
            "x.lock",
            "/x",
            "x/",
        ] {
            assert!(BranchName::parse(name).is_none(), "{name:?}");
        }
    }
}

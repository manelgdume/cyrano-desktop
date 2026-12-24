/// A folder with a branch of the repository checked out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worktree {
    pub path: String,
    /// `None` when it is on a commit and no branch.
    pub branch: Option<String>,
    /// The repository's own folder, which can't be deleted as a worktree.
    pub main: bool,
}

impl Worktree {
    /// Whether `path` is its folder, however it is written: git uses `/` on Windows too.
    pub fn is_at(&self, path: &str) -> bool {
        let plain = |p: &str| p.replace('\\', "/").trim_end_matches('/').to_string();
        let (mine, other) = (plain(&self.path), plain(path));
        // A drive letter means Windows, where case does not matter.
        let windows = mine.as_bytes().get(1) == Some(&b':');
        mine == other || (windows && mine.eq_ignore_ascii_case(&other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_the_same_however_it_is_written() {
        let at = |path: &str| Worktree {
            path: path.into(),
            branch: None,
            main: false,
        };

        assert!(at("C:/code/wt").is_at("c:\\code\\wt\\"));
        assert!(at("/code/wt").is_at("/code/wt/"));
        assert!(!at("/code/wt").is_at("/code/WT"));
    }
}

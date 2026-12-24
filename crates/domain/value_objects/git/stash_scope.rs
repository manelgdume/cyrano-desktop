/// Which changes a stash takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StashScope {
    /// Files git knows, staged or not.
    Tracked,
    /// Untracked files too.
    All,
    /// Only what is staged.
    Staged,
}

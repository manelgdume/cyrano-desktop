/// Which remotes to learn from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchScope {
    /// The one the branch follows.
    Upstream,
    /// The same, forgetting the branches deleted there.
    Pruned,
    All,
    /// The one with this name.
    Remote(String),
}

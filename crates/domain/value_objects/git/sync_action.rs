/// What to exchange with the branch's remote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncAction {
    /// Learn what the remote has, without touching the branch.
    Fetch,
    /// Fetch, and forget the remote branches that were deleted there.
    FetchPrune,
    /// Fetch from every remote.
    FetchAll,
    /// Bring the remote's commits in, merging unless git is set up to rebase.
    Pull,
    /// Bring the remote's commits in, with the local ones on top.
    PullRebase,
    /// Bring in the commits of another remote branch (`origin/x`).
    PullFrom {
        branch: String,
    },
    Push,
    /// Push the branch to the remote with this name.
    PushTo {
        remote: String,
    },
    /// Replace the remote branch, unless it has commits not seen here.
    ForcePush,
    /// Pull, rebasing, then push.
    Sync,
}

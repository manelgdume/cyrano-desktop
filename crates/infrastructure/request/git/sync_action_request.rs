use cyrano_domain::value_objects::SyncAction;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SyncActionRequest {
    /// From the remote the branch follows.
    Fetch,
    /// Fetch, and forget the remote branches that were deleted there.
    FetchPrune,
    /// Fetch from every remote.
    FetchAll,
    /// Merges, unless git is set up to rebase.
    Pull,
    /// Pull with the local commits on top of the remote's.
    PullRebase,
    /// Pull another remote branch (`origin/x`).
    PullFrom {
        branch: String,
    },
    Push,
    /// Push to the remote with this name.
    PushTo {
        remote: String,
    },
    /// Replaces the remote branch, unless it has commits never seen here.
    ForcePush,
    /// Pull, rebasing, then push.
    Sync,
}

impl From<SyncActionRequest> for SyncAction {
    fn from(action: SyncActionRequest) -> Self {
        match action {
            SyncActionRequest::Fetch => Self::Fetch,
            SyncActionRequest::FetchPrune => Self::FetchPrune,
            SyncActionRequest::FetchAll => Self::FetchAll,
            SyncActionRequest::Pull => Self::Pull,
            SyncActionRequest::PullRebase => Self::PullRebase,
            SyncActionRequest::PullFrom { branch } => Self::PullFrom { branch },
            SyncActionRequest::Push => Self::Push,
            SyncActionRequest::PushTo { remote } => Self::PushTo { remote },
            SyncActionRequest::ForcePush => Self::ForcePush,
            SyncActionRequest::Sync => Self::Sync,
        }
    }
}

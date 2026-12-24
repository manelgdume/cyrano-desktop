/// What to do with the remotes of a repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoteAction {
    Add {
        name: String,
        url: String,
    },
    /// Forget it, and its remote-tracking branches.
    Remove {
        name: String,
    },
}

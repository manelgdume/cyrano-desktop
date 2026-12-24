/// What to do with the tags of a repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TagAction {
    /// Tag the current commit; with a message, as an annotated tag.
    Create {
        name: String,
        message: Option<String>,
    },
    Delete {
        name: String,
    },
    DeleteRemote {
        remote: String,
        name: String,
    },
    /// Send every tag to the remote.
    Push,
}

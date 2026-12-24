use cyrano_domain::value_objects::TagAction;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TagActionRequest {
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

impl From<TagActionRequest> for TagAction {
    fn from(action: TagActionRequest) -> Self {
        match action {
            TagActionRequest::Create { name, message } => Self::Create { name, message },
            TagActionRequest::Delete { name } => Self::Delete { name },
            TagActionRequest::DeleteRemote { remote, name } => Self::DeleteRemote { remote, name },
            TagActionRequest::Push => Self::Push,
        }
    }
}

use cyrano_domain::value_objects::RemoteAction;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum RemoteActionRequest {
    Add { name: String, url: String },
    Remove { name: String },
}

impl From<RemoteActionRequest> for RemoteAction {
    fn from(action: RemoteActionRequest) -> Self {
        match action {
            RemoteActionRequest::Add { name, url } => Self::Add { name, url },
            RemoteActionRequest::Remove { name } => Self::Remove { name },
        }
    }
}

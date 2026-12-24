use cyrano_domain::entities::Remote;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RemoteResponse {
    pub name: String,
    /// Without the password or token it may carry.
    pub url: String,
}

impl From<Remote> for RemoteResponse {
    fn from(remote: Remote) -> Self {
        Self {
            name: remote.name,
            url: remote.url,
        }
    }
}

use crate::ipc::IpcError;
use crate::request::parse_id;
use cyrano_domain::entities::CustomEndpoint;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct CustomEndpointRequest {
    pub id: String,
    pub name: String,
    pub base_url: String,
}

impl TryFrom<CustomEndpointRequest> for CustomEndpoint {
    type Error = IpcError;

    fn try_from(endpoint: CustomEndpointRequest) -> Result<Self, IpcError> {
        Ok(Self {
            id: parse_id(&endpoint.id, "endpoint")?,
            name: endpoint.name,
            base_url: endpoint.base_url,
        })
    }
}

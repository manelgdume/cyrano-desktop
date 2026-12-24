use crate::response::{rfc3339, BlockResponse, RoleResponse};
use cyrano_domain::entities::Message;
use cyrano_domain::value_objects::Role;
use serde::Serialize;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MessageResponse {
    pub id: String,
    pub session_id: String,
    pub role: RoleResponse,
    pub blocks: Vec<BlockResponse>,
    pub model: Option<String>,
    pub created_at: String,
}

impl From<Message> for MessageResponse {
    fn from(message: Message) -> Self {
        Self {
            id: message.id.to_string(),
            session_id: message.session_id.to_string(),
            role: match message.role {
                Role::User => RoleResponse::User,
                Role::Assistant => RoleResponse::Assistant,
            },
            blocks: message.blocks.into_iter().map(Into::into).collect(),
            model: message.model.map(|model| model.key()),
            created_at: rfc3339(message.created_at),
        }
    }
}

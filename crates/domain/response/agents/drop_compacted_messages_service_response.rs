use crate::entities::Message;

/// What [`DropCompactedMessagesService`](crate::services::DropCompactedMessagesService) gives back.
pub struct DropCompactedMessagesServiceResponse {
    pub history: Vec<Message>,
}

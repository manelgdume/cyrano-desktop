use crate::entities::Message;

pub struct DropCompactedMessagesServiceRequest {
    pub history: Vec<Message>,
}

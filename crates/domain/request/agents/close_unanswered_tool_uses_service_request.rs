use crate::entities::Message;

pub struct CloseUnansweredToolUsesServiceRequest {
    pub history: Vec<Message>,
}

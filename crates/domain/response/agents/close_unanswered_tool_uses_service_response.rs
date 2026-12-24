use crate::entities::Message;

/// What [`CloseUnansweredToolUsesService`](crate::services::CloseUnansweredToolUsesService)
/// gives back.
pub struct CloseUnansweredToolUsesServiceResponse {
    pub history: Vec<Message>,
}

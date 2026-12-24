use cyrano_domain::entities::Message;

/// What [`StartAgentService`](crate::services::StartAgentService) takes.
pub struct StartAgentServiceRequest {
    /// Not stored yet: it is with its run.
    pub prompt: Message,
    /// What the conversation took up before it.
    pub context_tokens: u64,
}

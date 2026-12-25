use cyrano_domain::value_objects::CompactionEnd;

/// What [`CompactConversationService`](crate::services::CompactConversationService) returns.
#[derive(Debug)]
pub struct CompactConversationServiceResponse {
    pub end: CompactionEnd,
}

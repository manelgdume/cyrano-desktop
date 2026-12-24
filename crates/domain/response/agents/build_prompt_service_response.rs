use crate::entities::LlmRequest;

/// What [`BuildPromptService`](crate::services::BuildPromptService) gives back.
pub struct BuildPromptServiceResponse {
    pub request: LlmRequest,
}

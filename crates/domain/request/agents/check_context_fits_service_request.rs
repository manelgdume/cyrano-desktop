use crate::entities::LlmRequest;

pub struct CheckContextFitsServiceRequest<'a> {
    pub request: &'a LlmRequest,
    /// Tokens the model reads and writes at most.
    pub window: u64,
}

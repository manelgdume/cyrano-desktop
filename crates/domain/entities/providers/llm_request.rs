use crate::entities::{Message, PromptAttachments, ToolSpec};
use crate::value_objects::{Effort, ModelRef};

/// One request to a language model: the whole conversation so far plus the tools.
#[derive(Debug, Clone, PartialEq)]
pub struct LlmRequest {
    pub model: ModelRef,
    pub system: String,
    pub messages: Vec<Message>,
    /// What the messages' attachments hold.
    pub attachments: PromptAttachments,
    pub tools: Vec<ToolSpec>,
    pub max_tokens: u32,
    pub effort: Effort,
    /// Ask for faster output (only set for models that take it).
    pub fast: bool,
    /// Let the provider compact older context at this many input tokens (only set for
    /// models that take it).
    pub compact_at: Option<u64>,
}

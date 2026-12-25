use crate::entities::{LlmRequest, Message, PromptAttachments};
use crate::request::CheckContextFitsServiceRequest;
use crate::response::CheckContextFitsServiceResponse;
use crate::value_objects::{Block, PromptPart};

/// Whether a conversation leaves its model room to go on, by what the provider counted in the last
/// reply and an estimate of what came after it.
#[derive(Debug, Default, Clone, Copy)]
pub struct CheckContextFitsService;

impl CheckContextFitsService {
    const BYTES_PER_TOKEN: u64 = 4;
    const TOKENS_PER_IMAGE: u64 = 1_500;
    const PDF_BYTES_PER_TOKEN: u64 = 40;
    const VIDEO_BYTES_PER_TOKEN: u64 = 1_000;
    /// Room kept for the reply and what its tools say, in windows large enough for it.
    const RESERVE: u64 = 40_000;

    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self, request: CheckContextFitsServiceRequest<'_>) -> CheckContextFitsServiceResponse {
        let CheckContextFitsServiceRequest { request, window } = request;
        let reserve = (window / 5).max(Self::RESERVE.min(window / 3));
        let limit = window - reserve;
        // A summary would not help when the instructions and the tools are what takes the room.
        let conversation = Self::tokens_of(&request.messages, &request.attachments);
        CheckContextFitsServiceResponse {
            fits: conversation < limit / 4 || Self::tokens(request, conversation) < limit,
        }
    }

    /// Tokens the model will read. `conversation` is the estimate for all the messages.
    fn tokens(request: &LlmRequest, conversation: u64) -> u64 {
        let counted = request
            .messages
            .iter()
            .enumerate()
            .rev()
            .find_map(|(position, message)| {
                let tokens = message.usage?.context_tokens();
                (tokens > 0).then_some((position, tokens))
            });
        match counted {
            Some((position, tokens)) => {
                tokens + Self::tokens_of(&request.messages[position + 1..], &request.attachments)
            }
            None => {
                let tools: usize = request
                    .tools
                    .iter()
                    .map(|tool| tool.description.len() + tool.input_schema.to_string().len())
                    .sum();
                conversation + Self::tokens_in(request.system.len() + tools)
            }
        }
    }

    fn tokens_of(messages: &[Message], attachments: &PromptAttachments) -> u64 {
        messages
            .iter()
            .flat_map(|message| &message.blocks)
            .map(|block| match block {
                Block::Text { text } | Block::Compaction { summary: text } => Self::tokens_in(text.len()),
                // Most providers leave out the thinking of earlier replies.
                Block::Thinking { .. } => 0,
                Block::ToolUse { input, .. } => Self::tokens_in(input.to_string().len()),
                Block::ToolResult { content, .. } => Self::tokens_in(content.len()),
                // Counted below, with the ones of the tools.
                Block::Attachment { .. } => 0,
            })
            .chain(
                messages
                    .iter()
                    .flat_map(Message::files)
                    .filter_map(|file| attachments.0.get(&file.id))
                    .map(Self::tokens_of_part),
            )
            .sum()
    }

    fn tokens_of_part(part: &PromptPart) -> u64 {
        match part {
            PromptPart::Text(text) => Self::tokens_in(text.len()),
            PromptPart::Image { .. } => Self::TOKENS_PER_IMAGE,
            PromptPart::Pdf { data, .. } => data.len() as u64 / Self::PDF_BYTES_PER_TOKEN,
            PromptPart::Video { data, .. } => data.len() as u64 / Self::VIDEO_BYTES_PER_TOKEN,
        }
    }

    fn tokens_in(bytes: usize) -> u64 {
        bytes as u64 / Self::BYTES_PER_TOKEN
    }
}

#[cfg(test)]
#[path = "check_context_fits_service_tests.rs"]
mod tests;

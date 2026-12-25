use crate::request::WriteTranscriptServiceRequest;
use crate::response::WriteTranscriptServiceResponse;
use crate::value_objects::{Block, Role};

/// Writes a conversation as plain text, for a model to summarize. Long tool results are cut, and so
/// is the middle of a conversation that is longer than asked: how it began and where it is matter
/// the most.
#[derive(Debug, Default, Clone, Copy)]
pub struct WriteTranscriptService;

impl WriteTranscriptService {
    /// Of the input or the result of one tool call.
    const MAX_CALL_CHARS: usize = 2_000;

    pub fn new() -> Self {
        Self
    }

    pub fn execute(&self, request: WriteTranscriptServiceRequest<'_>) -> WriteTranscriptServiceResponse {
        let WriteTranscriptServiceRequest { messages, max_chars } = request;
        let transcript = messages
            .iter()
            .flat_map(|message| {
                message
                    .blocks
                    .iter()
                    .map(|block| Self::entry(message.role, block))
            })
            .flatten()
            .collect::<Vec<_>>()
            .join("\n\n");
        WriteTranscriptServiceResponse {
            transcript: Self::cut_middle(&transcript, max_chars),
        }
    }

    fn entry(role: Role, block: &Block) -> Option<String> {
        let author = match role {
            Role::User => "User",
            Role::Assistant => "Agent",
        };
        match block {
            Block::Text { text } => Some(format!("{author}: {text}")),
            Block::Thinking { .. } => None,
            Block::ToolUse { name, input, .. } => {
                let input = Self::cut_middle(&input.to_string(), Self::MAX_CALL_CHARS);
                Some(format!("Agent calls {name}: {input}"))
            }
            Block::ToolResult {
                content, is_error, ..
            } => {
                let kind = if *is_error { "Error" } else { "Result" };
                Some(format!(
                    "{kind}: {}",
                    Self::cut_middle(content, Self::MAX_CALL_CHARS)
                ))
            }
            Block::Compaction { summary } => Some(format!("Summary of what came before: {summary}")),
            Block::Attachment { attachment } => Some(attachment.label()),
        }
    }

    /// Keeps the first quarter and the end of a text that is too long.
    fn cut_middle(text: &str, max_chars: usize) -> String {
        let length = text.chars().count();
        if length <= max_chars {
            return text.to_string();
        }
        let start: String = text.chars().take(max_chars / 4).collect();
        let end: String = text.chars().skip(length - (max_chars - max_chars / 4)).collect();
        format!("{start}\n[{} characters left out]\n{end}", length - max_chars)
    }
}

#[cfg(test)]
#[path = "write_transcript_service_tests.rs"]
mod tests;

use crate::clients::llm::shared::EncodedFile;
use cyrano_domain::entities::{Message, PromptAttachments};
use cyrano_domain::value_objects::{Block, PromptPart, Role};
use serde_json::{json, Value};

/// The conversation as the Responses API takes it.
pub(super) struct OpenAiResponsesMessages;

impl OpenAiResponsesMessages {
    /// The conversation as Responses input items. `provider` is whose saved output items may
    /// be replayed as they are.
    pub(super) fn input(provider: &str, history: &[Message], attachments: &PromptAttachments) -> Vec<Value> {
        let mut items = Vec::new();
        for message in history {
            match message.role {
                Role::User => {
                    items.extend(message.blocks.iter().filter_map(Self::tool_result));
                    let parts = attachments.parts_of(message);
                    if !parts.is_empty() {
                        items.push(
                            json!({"type": "message", "role": "user", "content": Self::content(parts)}),
                        );
                    }
                }
                // Our own turns go back exactly as returned, reasoning included.
                Role::Assistant => items.extend(
                    Self::replayed_items(provider, message).unwrap_or_else(|| Self::rebuilt_items(message)),
                ),
            }
        }
        items
    }

    /// A string when it is only the user's text, or typed parts.
    fn content(parts: Vec<PromptPart>) -> Value {
        if let [PromptPart::Text(text)] = parts.as_slice() {
            return json!(text);
        }
        parts
            .into_iter()
            .map(|part| match part {
                PromptPart::Text(text) => json!({"type": "input_text", "text": text}),
                PromptPart::Image { attachment, data } => json!({
                    "type": "input_image",
                    "image_url": EncodedFile::data_url(&attachment, &data),
                }),
                PromptPart::Pdf { attachment, data } => json!({
                    "type": "input_file",
                    "filename": attachment.name,
                    "file_data": EncodedFile::data_url(&attachment, &data),
                }),
                // The API takes no video.
                PromptPart::Video { attachment, .. } => {
                    json!({"type": "input_text", "text": attachment.omission()})
                }
            })
            .collect()
    }

    fn tool_result(block: &Block) -> Option<Value> {
        match block {
            Block::ToolResult {
                tool_use_id, content, ..
            } => Some(json!({
                "type": "function_call_output",
                "call_id": tool_use_id,
                "output": content,
            })),
            _ => None,
        }
    }

    fn replayed_items(provider: &str, message: &Message) -> Option<Vec<Value>> {
        message
            .provider_state
            .as_ref()
            .filter(|state| state.provider == provider)
            .and_then(|state| serde_json::from_str(&state.data).ok())
    }

    /// Another provider's turn: its text, then its calls.
    fn rebuilt_items(message: &Message) -> Vec<Value> {
        let mut items = Vec::new();
        let text = message.text();
        if !text.is_empty() {
            items.push(json!({"type": "message", "role": "assistant", "content": text}));
        }
        items.extend(message.blocks.iter().filter_map(|block| match block {
            Block::ToolUse { id, name, input } => Some(json!({
                "type": "function_call",
                "call_id": id,
                "name": name,
                "arguments": input.to_string(),
            })),
            _ => None,
        }));
        items
    }
}

#[cfg(test)]
#[path = "openai_responses_messages_tests.rs"]
mod tests;

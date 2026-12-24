use crate::clients::llm::shared::EncodedFile;
use cyrano_domain::entities::{Message, PromptAttachments};
use cyrano_domain::value_objects::{Block, PromptPart, Role};
use serde_json::{json, Value};

/// The conversation as Chat Completions takes it.
pub(super) struct OpenAiChatMessages;

impl OpenAiChatMessages {
    /// The conversation as chat messages. With `reasoning`, assistant turns carry their
    /// thinking back as `reasoning_content` (DeepSeek answers 400 without it once tools are
    /// in play).
    pub(super) fn chat(
        system: &str,
        history: &[Message],
        attachments: &PromptAttachments,
        reasoning: bool,
    ) -> Vec<Value> {
        let mut messages = vec![json!({"role": "system", "content": system})];
        for message in history {
            match message.role {
                Role::User => {
                    messages.extend(Self::tool_results(message));
                    let parts = attachments.parts_of(message);
                    if !parts.is_empty() {
                        messages.push(json!({"role": "user", "content": Self::content(parts)}));
                    }
                }
                Role::Assistant => messages.push(Self::assistant_message(message, reasoning)),
            }
        }
        messages
    }

    /// A string when it is only the user's text (every server takes that), or typed parts.
    fn content(parts: Vec<PromptPart>) -> Value {
        if let [PromptPart::Text(text)] = parts.as_slice() {
            return json!(text);
        }
        parts
            .into_iter()
            .map(|part| match part {
                PromptPart::Text(text) => json!({"type": "text", "text": text}),
                PromptPart::Image { attachment, data } => json!({
                    "type": "image_url",
                    "image_url": {"url": EncodedFile::data_url(&attachment, &data)},
                }),
                PromptPart::Pdf { attachment, data } => json!({
                    "type": "file",
                    "file": {
                        "filename": attachment.name,
                        "file_data": EncodedFile::data_url(&attachment, &data),
                    },
                }),
                PromptPart::Video { attachment, data } => json!({
                    "type": "video_url",
                    "video_url": {"url": EncodedFile::data_url(&attachment, &data)},
                }),
            })
            .collect()
    }

    /// One `tool` message per result.
    fn tool_results(message: &Message) -> impl Iterator<Item = Value> + '_ {
        message.blocks.iter().filter_map(|block| match block {
            Block::ToolResult {
                tool_use_id, content, ..
            } => Some(json!({"role": "tool", "tool_call_id": tool_use_id, "content": content})),
            _ => None,
        })
    }

    fn assistant_message(message: &Message, reasoning: bool) -> Value {
        let text = message.text();
        let content = if text.is_empty() {
            Value::Null
        } else {
            Value::String(text)
        };
        let mut reply = json!({"role": "assistant", "content": content});
        let calls: Vec<Value> = message.blocks.iter().filter_map(Self::tool_call).collect();
        if !calls.is_empty() {
            reply["tool_calls"] = Value::Array(calls);
        }
        if reasoning {
            reply["reasoning_content"] = Value::String(Self::thought(message));
        }
        reply
    }

    fn tool_call(block: &Block) -> Option<Value> {
        match block {
            Block::ToolUse { id, name, input } => Some(json!({
                "id": id, "type": "function",
                "function": {"name": name, "arguments": input.to_string()}
            })),
            _ => None,
        }
    }

    /// All the thinking of a turn, joined.
    fn thought(message: &Message) -> String {
        message
            .blocks
            .iter()
            .filter_map(|block| match block {
                Block::Thinking { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "openai_chat_messages_tests.rs"]
mod tests;

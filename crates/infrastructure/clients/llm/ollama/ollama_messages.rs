use crate::clients::llm::shared::EncodedFile;
use cyrano_domain::entities::{Message, PromptAttachments};
use cyrano_domain::value_objects::{Block, PromptPart, Role};
use serde_json::{json, Value};
use std::collections::HashMap;

/// The conversation as Ollama takes it.
pub(super) struct OllamaMessages;

impl OllamaMessages {
    /// The conversation as Ollama chat messages. Tool results name their tool, and
    /// assistant turns carry their thinking back.
    pub(super) fn chat(system: &str, history: &[Message], attachments: &PromptAttachments) -> Vec<Value> {
        let mut messages = vec![json!({"role": "system", "content": system})];
        let mut names: HashMap<&str, &str> = HashMap::new();
        for message in history {
            match message.role {
                Role::User => {
                    messages.extend(Self::tool_results(message, &names));
                    let parts = attachments.parts_of(message);
                    if !parts.is_empty() {
                        messages.push(Self::user_message(parts));
                    }
                }
                Role::Assistant => {
                    names.extend(message.blocks.iter().filter_map(|block| match block {
                        Block::ToolUse { id, name, .. } => Some((id.as_str(), name.as_str())),
                        _ => None,
                    }));
                    messages.push(Self::assistant_message(message));
                }
            }
        }
        messages
    }

    /// Text in one piece, with the pictures beside it.
    fn user_message(parts: Vec<PromptPart>) -> Value {
        let mut texts = Vec::new();
        let mut images = Vec::new();
        for part in parts {
            match part {
                PromptPart::Text(text) => texts.push(text),
                PromptPart::Image { data, .. } => images.push(EncodedFile::base64(&data)),
                PromptPart::Pdf { attachment, .. } | PromptPart::Video { attachment, .. } => {
                    texts.push(attachment.omission());
                }
            }
        }
        let mut message = json!({"role": "user", "content": texts.join("\n\n")});
        if !images.is_empty() {
            message["images"] = json!(images);
        }
        message
    }

    /// One `tool` message per result. `names` holds the tool each call id was for.
    fn tool_results<'a>(
        message: &'a Message,
        names: &'a HashMap<&str, &str>,
    ) -> impl Iterator<Item = Value> + 'a {
        message.blocks.iter().filter_map(|block| match block {
            Block::ToolResult {
                tool_use_id, content, ..
            } => {
                let name = names.get(tool_use_id.as_str()).copied().unwrap_or("");
                Some(json!({"role": "tool", "tool_name": name, "content": content}))
            }
            _ => None,
        })
    }

    fn assistant_message(message: &Message) -> Value {
        let mut calls = Vec::new();
        let mut thinking = String::new();
        for block in &message.blocks {
            match block {
                Block::ToolUse { name, input, .. } => {
                    calls.push(json!({"function": {"name": name, "arguments": input}}));
                }
                Block::Thinking { text, .. } => thinking.push_str(text),
                _ => {}
            }
        }
        let mut reply = json!({"role": "assistant", "content": message.text()});
        if !calls.is_empty() {
            reply["tool_calls"] = Value::Array(calls);
        }
        if !thinking.is_empty() {
            reply["thinking"] = Value::String(thinking);
        }
        reply
    }
}

#[cfg(test)]
#[path = "ollama_messages_tests.rs"]
mod tests;

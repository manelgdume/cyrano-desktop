use super::gemini_client::GeminiClient;
use super::gemini_wire::Part;
use crate::clients::llm::shared::EncodedFile;
use cyrano_domain::entities::{Message, PromptAttachments};
use cyrano_domain::value_objects::{Block, PromptPart, Role};
use cyrano_shared::json::Lenient;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

/// The conversation as Gemini takes it.
pub(super) struct GeminiMessages;

impl GeminiMessages {
    /// The conversation as Gemini contents. Function responses name their function, and
    /// echo the call's `id` when Gemini gave one.
    pub(super) fn contents(history: &[Message], attachments: &PromptAttachments) -> Vec<Value> {
        let mut calls = SeenCalls::default();
        let mut contents = Vec::new();
        for message in history {
            let (role, parts) = match message.role {
                Role::Assistant => ("model", Self::model_parts(message, &mut calls)),
                Role::User => ("user", Self::user_parts(message, attachments, &calls)),
            };
            if let Some(parts) = parts {
                contents.push(json!({"role": role, "parts": parts}));
            }
        }
        contents
    }

    /// Our own turns replay their parts unchanged (thought signatures included), even when
    /// they have none; other turns are rebuilt.
    fn model_parts(message: &Message, calls: &mut SeenCalls) -> Option<Vec<Value>> {
        calls.note_names(message);
        if let Some(parts) = Self::replayed_parts(message) {
            calls.note_gemini_ids(&parts);
            return Some(parts);
        }
        let parts: Vec<Value> = message.blocks.iter().filter_map(Self::model_part).collect();
        (!parts.is_empty()).then_some(parts)
    }

    fn replayed_parts(message: &Message) -> Option<Vec<Value>> {
        message
            .provider_state
            .as_ref()
            .filter(|state| state.provider == GeminiClient::PROVIDER_ID)
            .and_then(|state| serde_json::from_str(&state.data).ok())
    }

    fn model_part(block: &Block) -> Option<Value> {
        match block {
            Block::Text { text } if !text.is_empty() => Some(json!({"text": text})),
            Block::ToolUse { name, input, .. } => {
                Some(json!({"functionCall": {"name": name, "args": input}}))
            }
            _ => None,
        }
    }

    /// Function responses first, then what the user wrote and attached.
    fn user_parts(
        message: &Message,
        attachments: &PromptAttachments,
        calls: &SeenCalls,
    ) -> Option<Vec<Value>> {
        let mut parts: Vec<Value> = message
            .blocks
            .iter()
            .filter_map(|block| calls.response(block))
            .collect();
        parts.extend(attachments.parts_of(message).into_iter().map(Self::part));
        (!parts.is_empty()).then_some(parts)
    }

    fn part(part: PromptPart) -> Value {
        match part {
            PromptPart::Text(text) => json!({"text": text}),
            PromptPart::Image { attachment, data }
            | PromptPart::Pdf { attachment, data }
            | PromptPart::Video { attachment, data } => json!({
                "inlineData": {
                    "mimeType": attachment.format.media_type(),
                    "data": EncodedFile::base64(&data),
                }
            }),
        }
    }
}

/// The calls seen so far while walking a conversation: what their responses must repeat.
#[derive(Default)]
struct SeenCalls {
    /// The function each call id was for.
    names: HashMap<String, String>,
    /// The ids Gemini gave, and not us.
    gemini_ids: HashSet<String>,
}

impl SeenCalls {
    fn note_names(&mut self, message: &Message) {
        for block in &message.blocks {
            if let Block::ToolUse { id, name, .. } = block {
                self.names.insert(id.clone(), name.clone());
            }
        }
    }

    fn note_gemini_ids(&mut self, parts: &[Value]) {
        for part in parts {
            let part: Part = Lenient::read(part);
            if let Some(id) = part.function_call.and_then(|call| call.id.0) {
                self.gemini_ids.insert(id);
            }
        }
    }

    /// The `functionResponse` part of a tool result.
    fn response(&self, block: &Block) -> Option<Value> {
        let Block::ToolResult {
            tool_use_id,
            content,
            is_error,
            ..
        } = block
        else {
            return None;
        };
        let mut response = json!({
            "name": self.names.get(tool_use_id).cloned().unwrap_or_default(),
            "response": if *is_error { json!({"error": content}) } else { json!({"content": content}) }
        });
        if self.gemini_ids.contains(tool_use_id) {
            response["id"] = json!(tool_use_id);
        }
        Some(json!({"functionResponse": response}))
    }
}

#[cfg(test)]
#[path = "gemini_messages_tests.rs"]
mod tests;

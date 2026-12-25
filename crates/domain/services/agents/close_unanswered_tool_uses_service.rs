use crate::entities::Message;
use crate::request::CloseUnansweredToolUsesServiceRequest;
use crate::response::CloseUnansweredToolUsesServiceResponse;
use crate::value_objects::{Block, Role};
use std::collections::HashSet;

/// Gives every tool call in a conversation a result. A run cut short (the app closed while a
/// tool ran or waited for permission) leaves calls without one, and every provider refuses a
/// conversation like that: each such call gets an error result right after its message.
#[derive(Debug, Default, Clone, Copy)]
pub struct CloseUnansweredToolUsesService;

impl CloseUnansweredToolUsesService {
    const INTERRUPTED: &'static str = "This call was interrupted before it finished, so it has no result.";

    pub fn new() -> Self {
        Self
    }

    pub fn execute(
        &self,
        input: CloseUnansweredToolUsesServiceRequest,
    ) -> CloseUnansweredToolUsesServiceResponse {
        let CloseUnansweredToolUsesServiceRequest { history } = input;
        let answered: HashSet<String> = history
            .iter()
            .flat_map(|message| message.blocks.iter())
            .filter_map(|block| match block {
                Block::ToolResult { tool_use_id, .. } => Some(tool_use_id.clone()),
                _ => None,
            })
            .collect();
        let mut closed = Vec::with_capacity(history.len());
        for message in history {
            let missing = Self::missing_results(&message, &answered);
            closed.push(message);
            if let Some(results) = missing {
                closed.push(results);
            }
        }
        CloseUnansweredToolUsesServiceResponse { history: closed }
    }

    /// An error result for each call of `message` that has none, as a user message.
    fn missing_results(message: &Message, answered: &HashSet<String>) -> Option<Message> {
        if message.role != Role::Assistant {
            return None;
        }
        let blocks: Vec<Block> = message
            .tool_uses()
            .filter(|(id, _, _)| !answered.contains(*id))
            .map(|(id, _, _)| Block::ToolResult {
                tool_use_id: id.to_string(),
                content: Self::INTERRUPTED.into(),
                is_error: true,
                attachments: vec![],
            })
            .collect();
        (!blocks.is_empty()).then(|| Message {
            role: Role::User,
            blocks,
            model: None,
            usage: None,
            provider_state: None,
            ..message.clone()
        })
    }
}

#[cfg(test)]
#[path = "close_unanswered_tool_uses_service_tests.rs"]
mod tests;

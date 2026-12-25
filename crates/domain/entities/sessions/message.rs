use crate::entities::{Attachment, MessageId, SessionId};
use crate::exceptions::{SessionError, SessionResult};
use crate::value_objects::{Block, ModelRef, ProviderState, Role, Usage};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use time::OffsetDateTime;

/// One message of a session's conversation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub id: MessageId,
    pub session_id: SessionId,
    pub role: Role,
    pub blocks: Vec<Block>,
    pub model: Option<ModelRef>,
    pub usage: Option<Usage>,
    pub provider_state: Option<ProviderState>,
    pub created_at: OffsetDateTime,
}

impl Message {
    /// Concatenated text blocks.
    pub fn text(&self) -> String {
        self.blocks
            .iter()
            .filter_map(|block| match block {
                Block::Text { text } => Some(text.as_str()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    pub fn tool_uses(&self) -> impl Iterator<Item = (&str, &str, &Value)> {
        self.blocks.iter().filter_map(|block| match block {
            Block::ToolUse { id, name, input } => Some((id.as_str(), name.as_str(), input)),
            _ => None,
        })
    }

    /// What the conversation up to this message says in short, when this is where it was compacted.
    pub fn summary(&self) -> Option<&str> {
        self.blocks.iter().find_map(|block| match block {
            Block::Compaction { summary } => Some(summary.as_str()),
            _ => None,
        })
    }

    /// Every file in it: those the user added, and the pictures the agent's tools gave.
    pub fn files(&self) -> impl Iterator<Item = &Attachment> {
        self.blocks.iter().flat_map(|block| match block {
            Block::Attachment { attachment } => std::slice::from_ref(attachment),
            Block::ToolResult { attachments, .. } => attachments,
            _ => &[],
        })
    }

    /// The files the user added.
    pub fn attachments(&self) -> impl Iterator<Item = &Attachment> {
        self.blocks.iter().filter_map(|block| match block {
            Block::Attachment { attachment } => Some(attachment),
            _ => None,
        })
    }

    /// Something the user sent: text, files or both.
    pub fn is_prompt(&self) -> bool {
        self.role == Role::User && (!self.text().trim().is_empty() || self.attachments().next().is_some())
    }

    /// Where the prompt with that id is in the conversation.
    pub fn find_prompt(history: &[Self], id: MessageId) -> SessionResult<usize> {
        history
            .iter()
            .position(|message| message.id == id && message.is_prompt())
            .ok_or_else(|| SessionError::InvalidValue {
                field: "message",
                reason: "not a prompt of this session".into(),
            })
    }

    /// The user's own turn, not the results of the agent's tools (sent with the same role).
    pub fn is_user_turn(&self) -> bool {
        self.role == Role::User && !self.is_tool_result()
    }

    pub fn is_tool_result(&self) -> bool {
        self.role == Role::User
            && self
                .blocks
                .iter()
                .any(|block| matches!(block, Block::ToolResult { .. }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn message(role: Role, block: Block) -> Message {
        Message {
            id: MessageId(Uuid::nil()),
            session_id: SessionId(Uuid::nil()),
            role,
            blocks: vec![block],
            model: None,
            usage: None,
            provider_state: None,
            created_at: OffsetDateTime::UNIX_EPOCH,
        }
    }

    #[test]
    fn tool_results_are_not_the_users_turn() {
        let text = Block::Text { text: "hi".into() };
        let result = Block::ToolResult {
            tool_use_id: "t".into(),
            content: "done".into(),
            is_error: false,
            attachments: vec![],
        };

        assert!(message(Role::User, text.clone()).is_user_turn());
        assert!(!message(Role::User, result).is_user_turn());
        assert!(!message(Role::Assistant, text).is_user_turn());
    }

    #[test]
    fn only_a_prompt_of_the_conversation_is_found() {
        let numbered = |number, role| Message {
            id: MessageId(Uuid::from_u128(number)),
            ..message(role, Block::Text { text: "hi".into() })
        };
        let history = [
            numbered(1, Role::User),
            numbered(2, Role::Assistant),
            numbered(3, Role::User),
        ];
        let find = |number| Message::find_prompt(&history, MessageId(Uuid::from_u128(number)));

        assert_eq!(find(3).ok(), Some(2));
        assert!(matches!(
            find(2),
            Err(SessionError::InvalidValue { field: "message", .. })
        ));
        assert!(matches!(
            find(4),
            Err(SessionError::InvalidValue { field: "message", .. })
        ));
    }
}

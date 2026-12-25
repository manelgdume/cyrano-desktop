use crate::entities::NewAttachment;
use crate::value_objects::TurnEnd;
use serde_json::Value;

/// What a tool returns to the model, plus details for its ToolCard.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolOutcome {
    pub content: String,
    pub is_error: bool,
    pub meta: Value,
    /// Set when the turn ends after this call.
    pub ends_turn: Option<TurnEnd>,
    /// Pictures for the model to see.
    pub images: Vec<NewAttachment>,
}

impl ToolOutcome {
    pub fn ok(content: impl Into<String>, meta: Value) -> Self {
        Self {
            content: content.into(),
            is_error: false,
            meta,
            ends_turn: None,
            images: vec![],
        }
    }

    /// The user stopped the agent before the call was over.
    pub fn stopped(content: impl Into<String>) -> Self {
        Self {
            ends_turn: Some(TurnEnd::Stopped),
            ..Self::error(content)
        }
    }

    pub fn error(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            is_error: true,
            meta: Value::Null,
            ends_turn: None,
            images: vec![],
        }
    }
}

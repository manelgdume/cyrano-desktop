use crate::entities::Attachment;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Provider-neutral content of a message.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Block {
    Text {
        text: String,
    },
    /// Reasoning the provider chose to show (a summary on Anthropic).
    Thinking {
        text: String,
        #[serde(default)]
        duration_ms: Option<u64>,
    },
    ToolUse {
        id: String,
        name: String,
        input: Value,
    },
    ToolResult {
        tool_use_id: String,
        content: String,
        #[serde(default)]
        is_error: bool,
        /// Pictures the tool gave.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        attachments: Vec<Attachment>,
    },
    /// The conversation up to here got too long: this takes its place for the model.
    Compaction {
        summary: String,
    },
    /// A file the user added to the prompt.
    Attachment {
        attachment: Attachment,
    },
}

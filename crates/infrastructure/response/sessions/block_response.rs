use crate::response::{n32, AttachmentResponse};
use cyrano_domain::value_objects::Block;
use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(tag = "type", rename_all = "snake_case", rename_all_fields = "camelCase")]
pub enum BlockResponse {
    Text {
        text: String,
    },
    Thinking {
        text: String,
        duration_ms: Option<u32>,
    },
    ToolUse {
        id: String,
        name: String,
        input: Value,
    },
    ToolResult {
        tool_use_id: String,
        content: String,
        is_error: bool,
        attachments: Vec<AttachmentResponse>,
    },
    Compaction {
        summary: String,
    },
    Attachment {
        attachment: AttachmentResponse,
    },
}

impl From<Block> for BlockResponse {
    fn from(block: Block) -> Self {
        match block {
            Block::Text { text } => Self::Text { text },
            Block::Thinking { text, duration_ms } => Self::Thinking {
                text,
                duration_ms: duration_ms.map(n32),
            },
            Block::ToolUse { id, name, input } => Self::ToolUse { id, name, input },
            Block::ToolResult {
                tool_use_id,
                content,
                is_error,
                attachments,
            } => Self::ToolResult {
                tool_use_id,
                content,
                is_error,
                attachments: attachments.into_iter().map(Into::into).collect(),
            },
            Block::Compaction { summary } => Self::Compaction { summary },
            Block::Attachment { attachment } => Self::Attachment {
                attachment: attachment.into(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_are_tagged_with_camel_case_fields() {
        let block = Block::ToolResult {
            tool_use_id: "t".into(),
            content: "x".into(),
            is_error: true,
            attachments: vec![],
        };

        let json = serde_json::to_value(BlockResponse::from(block)).unwrap();

        assert_eq!(json["type"], "tool_result");
        assert_eq!(json["toolUseId"], "t");
        assert_eq!(json["isError"], true);
    }
}

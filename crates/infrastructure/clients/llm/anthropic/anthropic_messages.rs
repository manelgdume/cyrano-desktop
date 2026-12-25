use super::anthropic_client::AnthropicClient;
use crate::clients::llm::shared::EncodedFile;
use anthropic::types::beta::messages::{
    BetaBase64ImageSourceMediaType, BetaContentBlockParam, BetaImageBlockParam, BetaImageBlockParamSource,
    BetaMessage, BetaMessageParam, BetaRequestDocumentBlock, BetaRequestDocumentBlockSource,
    BetaTextBlockParam, BetaToolResultBlockParam, BetaToolUseBlockParam,
};
use cyrano_domain::entities::{Message, PromptAttachments};
use cyrano_domain::exceptions::ProviderResult;
use cyrano_domain::value_objects::{Block, PromptPart, Role};

/// The conversation as Claude takes it.
pub(super) struct AnthropicMessages;

impl AnthropicMessages {
    pub(super) fn history(
        messages: &[Message],
        attachments: &PromptAttachments,
    ) -> ProviderResult<Vec<BetaMessageParam>> {
        let mut params = Vec::new();
        for message in messages {
            match message.role {
                Role::Assistant => params.extend(Self::assistant_message(message)?),
                Role::User => params.extend(Self::user_messages(message, attachments)?),
            }
        }
        Ok(params)
    }

    /// An assistant turn of ours that holds a `compaction` block.
    pub(super) fn has_compaction(message: &Message) -> bool {
        message.provider_state.as_ref().is_some_and(|state| {
            state.provider == AnthropicClient::PROVIDER_ID && state.data.contains("\"type\":\"compaction\"")
        })
    }

    /// Our own turns go back as they came; another provider's keep their text and calls.
    fn assistant_message(message: &Message) -> ProviderResult<Option<BetaMessageParam>> {
        let own_state = message
            .provider_state
            .as_ref()
            .filter(|state| state.provider == AnthropicClient::PROVIDER_ID);
        if let Some(state) = own_state {
            let raw: BetaMessage = serde_json::from_str(&state.data).map_err(AnthropicClient::failure)?;
            return Ok(Some(BetaMessageParam::from(raw)));
        }
        let blocks: Vec<BetaContentBlockParam> =
            message.blocks.iter().filter_map(Self::rebuilt_block).collect();
        Ok((!blocks.is_empty()).then(|| BetaMessageParam::assistant(blocks)))
    }

    fn rebuilt_block(block: &Block) -> Option<BetaContentBlockParam> {
        match block {
            Block::Text { text } if !text.is_empty() => Some(BetaTextBlockParam::new(text.clone()).into()),
            Block::ToolUse { id, name, input } => Some(
                BetaToolUseBlockParam::builder()
                    .id(id.clone())
                    .input(input.clone())
                    .name(name.clone())
                    .build()
                    .into(),
            ),
            _ => None,
        }
    }

    /// The tool results, then what the user wrote and attached, each in its own message.
    fn user_messages(
        message: &Message,
        attachments: &PromptAttachments,
    ) -> ProviderResult<Vec<BetaMessageParam>> {
        let mut params = Vec::new();
        let results: Vec<BetaToolResultBlockParam> =
            message.blocks.iter().filter_map(Self::tool_result).collect();
        if !results.is_empty() {
            params.push(BetaMessageParam::user(results));
        }
        let blocks = attachments
            .parts_of(message)
            .into_iter()
            .map(Self::block)
            .collect::<ProviderResult<Vec<_>>>()?;
        if !blocks.is_empty() {
            params.push(BetaMessageParam::user(blocks));
        }
        Ok(params)
    }

    fn tool_result(block: &Block) -> Option<BetaToolResultBlockParam> {
        match block {
            Block::ToolResult {
                tool_use_id,
                content,
                is_error,
                ..
            } => Some(
                BetaToolResultBlockParam::new(tool_use_id.clone())
                    .content(content.clone())
                    .is_error(*is_error),
            ),
            _ => None,
        }
    }

    fn block(part: PromptPart) -> ProviderResult<BetaContentBlockParam> {
        Ok(match part {
            PromptPart::Text(text) => BetaTextBlockParam::new(text).into(),
            PromptPart::Image { attachment, data } => {
                let media_type = BetaBase64ImageSourceMediaType::try_from(attachment.format.media_type())
                    .map_err(|_| AnthropicClient::failure(attachment.omission()))?;
                let source = BetaImageBlockParamSource::base64(EncodedFile::base64(&data), media_type);
                BetaContentBlockParam::Image(BetaImageBlockParam::new(source))
            }
            PromptPart::Pdf { attachment, data } => {
                let source = BetaRequestDocumentBlockSource::base64(EncodedFile::base64(&data));
                BetaRequestDocumentBlock::new(source)
                    .title(attachment.name)
                    .into()
            }
            // The API takes no video.
            PromptPart::Video { attachment, .. } => BetaTextBlockParam::new(attachment.omission()).into(),
        })
    }
}

#[cfg(test)]
#[path = "anthropic_messages_tests.rs"]
mod tests;

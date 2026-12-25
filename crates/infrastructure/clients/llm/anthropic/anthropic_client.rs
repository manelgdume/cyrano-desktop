//! Anthropic Messages API through the official `anthropic` SDK.
//!
//! - Streams text and thinking summaries as they arrive.
//! - Adaptive thinking with summarized display; the depth comes from the session's effort.
//! - Server-side refusal fallbacks on the models that support them.
//! - Replays its own turns byte for byte from `ProviderState` (signed thinking blocks).

use super::anthropic_messages::AnthropicMessages;
use super::anthropic_model::AnthropicModel;
use super::anthropic_reply::AnthropicReply;
use crate::clients::llm::shared::{LlmClient, ProviderFailure};
use anthropic::types::beta::messages::{
    BetaCacheControlEphemeral, BetaCompact20260112Edit, BetaContextManagementConfig, BetaFallbacksParam,
    BetaInputTokensTrigger, BetaOutputConfig, BetaSpeed, BetaThinkingConfigAdaptive,
    BetaThinkingConfigBetweenTools, BetaThinkingConfigDisabled, BetaThinkingDisplayMode, BetaTool,
    BetaToolInputSchema, MessageCreateParams,
};
use anthropic::Client;
use async_trait::async_trait;
use cyrano_domain::entities::{LlmRequest, LlmTurn, ModelInfo, ProviderSpec, ToolSpec};
use cyrano_domain::exceptions::{ProviderError, ProviderResult};
use cyrano_domain::ports::LlmEventFn;
use cyrano_domain::value_objects::{Effort, ModelRef};

pub(crate) struct AnthropicClient {
    client: Client,
}

impl AnthropicClient {
    /// Whose models these are, and whose saved replies can go back as they came.
    pub(super) const PROVIDER_ID: &str = ProviderSpec::ANTHROPIC;

    pub(crate) fn new(api_key: &str, base_url: Option<&str>) -> ProviderResult<Self> {
        let mut builder = Client::builder().api_key(api_key);
        if let Some(url) = base_url {
            builder = builder.base_url(url);
        }
        Ok(Self {
            client: builder.build().map_err(Self::failure)?,
        })
    }

    pub(super) fn failure(reason: impl std::fmt::Display) -> ProviderError {
        ProviderError::request_failed(format!("Anthropic: {reason}"))
    }

    /// What went wrong with a reply, which the SDK has already asked for again when it could.
    fn broken_reply(error: anthropic::Error) -> ProviderError {
        let reason = format!("Anthropic: {error}");
        match &error {
            anthropic::Error::Api(answer) => {
                ProviderFailure::of_status(answer.status(), answer.headers(), reason)
            }
            _ if error.is_retryable() || error.is_connect() || error.is_timeout() => {
                ProviderFailure::of_broken_reply(reason)
            }
            _ => ProviderError::RequestFailed(reason),
        }
    }

    /// Models served when the Models API is unreachable.
    fn fallback_models() -> Vec<ModelInfo> {
        [
            ("claude-opus-5-5", "Claude Opus 5.5"),
            ("claude-sonnet-5-5", "Claude Sonnet 5.5"),
            ("claude-haiku-5-5", "Claude Haiku 5.5"),
            ("claude-fable-5-2", "Claude Fable 5.2"),
        ]
        .into_iter()
        .map(|(id, label)| ModelInfo {
            model: ModelRef::new(Self::PROVIDER_ID, id),
            label: label.into(),
            context_window: 1_000_000,
            local: false,
            options: Default::default(),
            inputs: None,
        })
        .collect()
    }

    fn params(request: &LlmRequest) -> ProviderResult<MessageCreateParams> {
        let model = AnthropicModel::new(&request.model.model_id);
        let mut params = MessageCreateParams::new(
            request.model.model_id.clone(),
            AnthropicMessages::history(&request.messages, &request.attachments)?,
            i64::from(request.max_tokens),
        )
        .system(request.system.clone())
        .cache_control(BetaCacheControlEphemeral::new());
        params = Self::with_thinking(params, &model, request.effort);
        params = Self::with_compaction(params, request);
        if request.fast {
            // Only set for models that take it (Opus 5.5, Fable 5.2, Mythos 5.2).
            params = params.speed(BetaSpeed::Fast);
        }
        if model.has_fallbacks() {
            params = params
                .add_beta("server-side-fallback-2026-07-01")
                .fallbacks(BetaFallbacksParam::Default);
        }
        Self::with_tools(params, &request.tools)
    }

    fn with_thinking(
        params: MessageCreateParams,
        model: &AnthropicModel<'_>,
        effort: Effort,
    ) -> MessageCreateParams {
        if !model.thinks_adaptively() {
            return params;
        }
        if effort != Effort::Off {
            return params
                .thinking(BetaThinkingConfigAdaptive::new().display(BetaThinkingDisplayMode::Summarized))
                .output_config(BetaOutputConfig::new().effort(model.effort(effort)));
        }
        // Thinking off, at the model's default effort (`high` or below, where every
        // model that allows it accepts it).
        if model.always_thinks() {
            params.thinking(BetaThinkingConfigBetweenTools::new())
        } else {
            params.thinking(BetaThinkingConfigDisabled::new())
        }
    }

    fn with_compaction(params: MessageCreateParams, request: &LlmRequest) -> MessageCreateParams {
        if let Some(threshold) = request.compact_at {
            let trigger = BetaInputTokensTrigger::new(threshold as i64);
            let edit = BetaCompact20260112Edit::new().trigger(trigger);
            params
                .add_beta("compact-2026-01-12")
                .context_management(BetaContextManagementConfig::new().add_edit(edit))
        } else if request.messages.iter().any(AnthropicMessages::has_compaction) {
            // Earlier turns hold a compaction block: the API needs the beta to read it.
            params.add_beta("compact-2026-01-12")
        } else {
            params
        }
    }

    fn with_tools(
        mut params: MessageCreateParams,
        tools: &[ToolSpec],
    ) -> ProviderResult<MessageCreateParams> {
        for tool in tools {
            let schema = BetaToolInputSchema::try_from(tool.input_schema.clone()).map_err(Self::failure)?;
            params = params.add_tool(
                BetaTool::new(tool.name.clone(), schema)
                    .description(tool.description.clone())
                    .eager_input_streaming(true),
            );
        }
        Ok(params)
    }
}

#[async_trait]
impl LlmClient for AnthropicClient {
    async fn list_models(&self) -> ProviderResult<Vec<ModelInfo>> {
        let mut pager = self
            .client
            .models()
            .list(anthropic::types::models::ModelListParams::new())
            .auto_pager();
        let mut models = Vec::new();
        while let Some(model) = pager.try_next().await.map_err(Self::failure)? {
            models.push(ModelInfo {
                model: ModelRef::new(Self::PROVIDER_ID, model.id.clone()),
                label: model.display_name.clone(),
                context_window: model.max_input_tokens.unwrap_or(200_000).max(0) as u64,
                local: false,
                options: Default::default(),
                inputs: None,
            });
        }
        if models.is_empty() {
            models = Self::fallback_models();
        }
        Ok(models)
    }

    async fn test(&self) -> ProviderResult<()> {
        self.client
            .models()
            .list(anthropic::types::models::ModelListParams::new())
            .await
            .map(|_| ())
            .map_err(Self::failure)
    }

    async fn stream(&self, request: LlmRequest, on_event: LlmEventFn<'_>) -> ProviderResult<LlmTurn> {
        let mut stream = self
            .client
            .beta()
            .messages()
            .create_stream(Self::params(&request)?)
            .accumulate()
            .await
            .map_err(|error| Self::broken_reply(error.into()))?;
        let mut reply = AnthropicReply::new(on_event);
        while let Some(event) = stream
            .try_next()
            .await
            .map_err(|error| Self::broken_reply(error.into()))?
        {
            reply.read(&event);
        }
        let message = stream
            .final_message()
            .await
            .map_err(|error| Self::broken_reply(error.into()))?;
        reply.finish(message)
    }
}

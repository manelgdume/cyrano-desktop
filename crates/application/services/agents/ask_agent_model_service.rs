use crate::request::{
    AskAgentModelServiceRequest, BuildAgentRequestServiceRequest, CompactConversationServiceRequest,
    StreamAgentTurnServiceRequest,
};
use crate::response::AskAgentModelServiceResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{
    BuildAgentRequestService, CompactConversationService, ListAllModelsService, StreamAgentTurnService,
};
use cyrano_domain::entities::{AgentRunId, LlmRequest};
use cyrano_domain::exceptions::ProviderError;
use cyrano_domain::request::CheckContextFitsServiceRequest;
use cyrano_domain::services::CheckContextFitsService;
use cyrano_domain::value_objects::{AgentTurn, CompactionEnd, ModelAnswer, ModelRef, ReplyUse};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`AskAgentModelService`] needs.
pub struct AskAgentModelServiceDeps {
    pub models: Arc<ListAllModelsService>,
    pub build_request: Arc<BuildAgentRequestService>,
    pub stream_turn: Arc<StreamAgentTurnService>,
    pub compact: Arc<CompactConversationService>,
}

/// Gets the agent's next reply from its model. A conversation that is about to fill the model's
/// window, or that the provider says does not fit, is compacted first.
pub struct AskAgentModelService {
    deps: AskAgentModelServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl AskAgentModelService {
    pub fn new(deps: AskAgentModelServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(
        &self,
        request: AskAgentModelServiceRequest<'a>,
    ) -> Result<AskAgentModelServiceResponse, DomainError> {
        let AskAgentModelServiceRequest { run_id, conversation } = request;
        let window = self.window_of(conversation.model).await;
        let request = self.build(conversation).await?;
        if Self::fits(&request, window) {
            if let ModelAnswer::Turn(turn) = self.ask(&conversation, run_id, request).await? {
                return Ok(AskAgentModelServiceResponse { turn });
            }
        }
        let compaction = CompactConversationServiceRequest {
            run_id,
            session: conversation.session,
            model: conversation.model,
            window,
        };
        if self.deps.compact.execute(compaction).await?.end == CompactionEnd::Stopped {
            let turn = AgentTurn::Stopped(Vec::new());
            return Ok(AskAgentModelServiceResponse { turn });
        }
        let request = self.build(conversation).await?;
        match self.ask(&conversation, run_id, request).await? {
            ModelAnswer::Turn(turn) => Ok(AskAgentModelServiceResponse { turn }),
            ModelAnswer::ContextExceeded(reason) => Err(ProviderError::ContextExceeded(reason).into()),
        }
    }
}

impl AskAgentModelService {
    /// `None` when it is not known: the provider tells when the conversation does not fit.
    async fn window_of(&self, model: &ModelRef) -> Option<u64> {
        let listed = self.deps.models.execute().await.ok()?.models;
        listed
            .into_iter()
            .find(|listed_model| &listed_model.model == model)
            .map(|listed_model| listed_model.context_window)
            .filter(|window| *window > 0)
    }

    fn fits(request: &LlmRequest, window: Option<u64>) -> bool {
        window.is_none_or(|window| {
            CheckContextFitsService::new()
                .execute(CheckContextFitsServiceRequest { request, window })
                .fits
        })
    }

    async fn build(&self, input: BuildAgentRequestServiceRequest<'_>) -> Result<LlmRequest, DomainError> {
        Ok(self.deps.build_request.execute(input).await?.request)
    }

    async fn ask(
        &self,
        conversation: &BuildAgentRequestServiceRequest<'_>,
        run_id: AgentRunId,
        request: LlmRequest,
    ) -> Result<ModelAnswer, DomainError> {
        self.deps
            .stream_turn
            .execute(StreamAgentTurnServiceRequest {
                session_id: conversation.session.id,
                billed_session_id: conversation.session.visible_id(),
                run_id,
                model: conversation.model,
                reply_use: ReplyUse::Conversation,
                request,
            })
            .await
            .map(|response| response.answer)
    }
}

#[cfg(test)]
#[path = "ask_agent_model_service_tests.rs"]
mod tests;

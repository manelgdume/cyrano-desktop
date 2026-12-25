use crate::request::{
    BuildAgentRequestServiceRequest, ListToolSpecsServiceRequest, LoadPromptAttachmentsServiceRequest,
    ReadProjectInstructionsServiceRequest,
};
use crate::response::BuildAgentRequestServiceResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{ListToolSpecsService, LoadPromptAttachmentsService, ReadProjectInstructionsService};
use cyrano_domain::entities::{Message, PromptAttachments, Session, SessionId, ToolSpec};
use cyrano_domain::ports::ListSkills;
use cyrano_domain::repositories::{MessageRepository, SettingsRepository};
use cyrano_domain::request::{
    BuildPromptServiceRequest, ClampEffortServiceRequest, CloseUnansweredToolUsesServiceRequest,
    DropCompactedMessagesServiceRequest, GetModelOptionsServiceRequest,
};
use cyrano_domain::services::{
    BuildPromptService, ClampEffortService, CloseUnansweredToolUsesService, DropCompactedMessagesService,
    GetModelOptionsService,
};
use cyrano_domain::value_objects::{Effort, ModelOptions, ModelRef};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

const MAX_TOKENS: u32 = 64_000;

/// What [`BuildAgentRequestService`] needs.
pub struct BuildAgentRequestServiceDeps {
    pub settings: Arc<dyn SettingsRepository>,
    pub messages: Arc<dyn MessageRepository>,
    pub tool_specs: Arc<ListToolSpecsService>,
    pub load_attachments: Arc<LoadPromptAttachmentsService>,
    pub instructions: Arc<ReadProjectInstructionsService>,
    pub skills: Arc<dyn ListSkills>,
}

/// The request for the next model call: the mode's prompt, what the project says, history, skills,
/// tools and the model options the session asks for, limited to what the model takes.
pub struct BuildAgentRequestService {
    deps: BuildAgentRequestServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl BuildAgentRequestService {
    pub fn new(deps: BuildAgentRequestServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(
        &self,
        request: BuildAgentRequestServiceRequest<'a>,
    ) -> Result<BuildAgentRequestServiceResponse, DomainError> {
        let BuildAgentRequestServiceRequest {
            session,
            project,
            workdir,
            model,
        } = request;
        let settings = self.deps.settings.get().await?;
        let options = GetModelOptionsService::new()
            .execute(GetModelOptionsServiceRequest { model })
            .options;
        let history = self.history(session.id).await?;
        let attachments = self.attachments(&history, model).await?;
        let skills = self.deps.skills.execute().await;
        let tools = self.tools(session).await;
        let instructions = self
            .deps
            .instructions
            .execute(ReadProjectInstructionsServiceRequest { workdir })
            .await
            .files;
        let effort = Self::effort(session.effort.unwrap_or(settings.effort), &options);
        let request = BuildPromptService::new()
            .execute(BuildPromptServiceRequest {
                project,
                workdir,
                branch: session.branch.as_deref(),
                os: std::env::consts::OS,
                permission_mode: settings.permission_mode,
                agent_mode: session.agent_mode,
                role: session.role(),
                instructions: &instructions,
                skills: &skills,
                history,
                attachments,
                tools,
                model: model.clone(),
                effort,
                fast: session.fast && options.fast,
                compact_at: session
                    .compact_at
                    .filter(|threshold| options.compaction.contains(threshold)),
                max_tokens: MAX_TOKENS,
                custom_prompt: settings.agent_modes.get(session.agent_mode).prompt.as_deref(),
            })
            .request;
        Ok(BuildAgentRequestServiceResponse { request })
    }
}

impl BuildAgentRequestService {
    /// The conversation as providers take it: from its last summary on. A run cut short leaves calls without a result,
    /// which none accepts.
    async fn history(&self, session_id: SessionId) -> Result<Vec<Message>, DomainError> {
        let history = self.deps.messages.list_by_session(session_id).await?;
        let history = DropCompactedMessagesService::new()
            .execute(DropCompactedMessagesServiceRequest { history })
            .history;
        Ok(CloseUnansweredToolUsesService::new()
            .execute(CloseUnansweredToolUsesServiceRequest { history })
            .history)
    }

    async fn attachments(
        &self,
        history: &[Message],
        model: &ModelRef,
    ) -> Result<PromptAttachments, DomainError> {
        self.deps
            .load_attachments
            .execute(LoadPromptAttachmentsServiceRequest { history, model })
            .await
            .map(|response| response.attachments)
    }

    async fn tools(&self, session: &Session) -> Vec<ToolSpec> {
        self.deps
            .tool_specs
            .execute(ListToolSpecsServiceRequest {
                agent_mode: session.agent_mode,
                role: session.role(),
            })
            .await
            .specs
    }

    /// The level closest to the wanted one that the model takes.
    fn effort(wanted: Effort, options: &ModelOptions) -> Effort {
        ClampEffortService::new()
            .execute(ClampEffortServiceRequest {
                wanted,
                supported: &options.efforts,
            })
            .effort
    }
}

#[cfg(test)]
#[path = "build_agent_request_service_tests.rs"]
mod tests;

use crate::request::{GetProjectServiceRequest, StartAgentSessionUseCaseRequest};
use crate::response::StartAgentSessionUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::GetProjectService;
use cyrano_domain::entities::{Session, SessionId};
use cyrano_domain::exceptions::SessionError;
use cyrano_domain::ports::{CurrentTime, GenerateId};
use cyrano_domain::repositories::{SessionRepository, SettingsRepository};
use cyrano_domain::request::BuildBranchNameServiceRequest;
use cyrano_domain::services::BuildBranchNameService;
use cyrano_domain::value_objects::BranchName;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`StartAgentSessionUseCase`] needs.
pub struct StartAgentSessionUseCaseDeps {
    pub get_project: Arc<GetProjectService>,
    pub sessions: Arc<dyn SessionRepository>,
    pub settings: Arc<dyn SettingsRepository>,
    pub ids: Arc<dyn GenerateId>,
    pub clock: Arc<dyn CurrentTime>,
}

/// "New agent": creates a session with the default model.
/// The agent starts working when the first prompt is sent (F2).
pub struct StartAgentSessionUseCase {
    deps: StartAgentSessionUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl StartAgentSessionUseCase {
    pub fn new(deps: StartAgentSessionUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        input: StartAgentSessionUseCaseRequest,
    ) -> Result<StartAgentSessionUseCaseResponse, DomainError> {
        self.deps
            .get_project
            .execute(GetProjectServiceRequest { id: input.project_id })
            .await?;
        let settings = self.deps.settings.get().await?;
        let id = SessionId(self.deps.ids.execute());
        let base_branch = Self::checked_base_branch(input.base_branch)?;
        let title = Self::title_or_default(input.title);
        let branch = Self::branch_for(id, &title);
        let now = self.deps.clock.execute();
        let session = Session {
            title,
            branch: Some(branch),
            base_branch,
            model: settings.default_model,
            ..Session::new(id, input.project_id, now)
        };
        self.deps.sessions.create(&session).await?;
        Ok(StartAgentSessionUseCaseResponse { session })
    }
}

impl StartAgentSessionUseCase {
    /// The branch the worktree starts from; blank means the checked-out one.
    fn checked_base_branch(name: Option<String>) -> Result<Option<String>, DomainError> {
        match name.filter(|name| !name.trim().is_empty()) {
            None => Ok(None),
            Some(name) => BranchName::parse(&name)
                .map(|branch| Some(branch.into_string()))
                .ok_or_else(|| {
                    SessionError::InvalidValue {
                        field: "base_branch",
                        reason: format!("`{name}` is not a branch name"),
                    }
                    .into()
                }),
        }
    }

    fn title_or_default(title: Option<String>) -> String {
        title
            .map(|title| title.trim().to_string())
            .filter(|title| !title.is_empty())
            .unwrap_or_else(|| Session::DEFAULT_TITLE.to_string())
    }

    /// Until the first prompt names the task, the branch is unique per session.
    fn branch_for(id: SessionId, title: &str) -> String {
        if title != Session::DEFAULT_TITLE {
            return Self::branch_name(title);
        }
        // The tail of a UUID v7 is random; its head is a timestamp.
        let simple = id.as_uuid().simple().to_string();
        format!("{}-{}", Self::branch_name("task"), &simple[simple.len() - 8..])
    }

    fn branch_name(title: &str) -> String {
        BuildBranchNameService::new()
            .execute(BuildBranchNameServiceRequest { title })
            .branch
    }
}

#[cfg(test)]
#[path = "start_agent_session_use_case_tests.rs"]
mod tests;

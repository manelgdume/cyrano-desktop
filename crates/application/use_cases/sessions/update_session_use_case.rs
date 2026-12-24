use crate::request::{GetSessionServiceRequest, UpdateSessionServiceRequest, UpdateSessionUseCaseRequest};
use crate::response::UpdateSessionUseCaseResponse;
#[cfg_attr(test, mockall_double::double)]
use crate::services::{GetSessionService, UpdateSessionService};
use cyrano_domain::entities::SessionId;
use cyrano_domain::exceptions::SessionError;
use cyrano_domain::repositories::AgentRunRepository;
use cyrano_domain::value_objects::{BranchName, Change, SessionChanges};
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`UpdateSessionUseCase`] needs.
pub struct UpdateSessionUseCaseDeps {
    pub get_session: Arc<GetSessionService>,
    pub runs: Arc<dyn AgentRunRepository>,
    pub update_session: Arc<UpdateSessionService>,
}

/// Changes what the user picks in the composer and the session header.
pub struct UpdateSessionUseCase {
    deps: UpdateSessionUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl UpdateSessionUseCase {
    pub fn new(deps: UpdateSessionUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        input: UpdateSessionUseCaseRequest,
    ) -> Result<UpdateSessionUseCaseResponse, DomainError> {
        let UpdateSessionUseCaseRequest { session_id, changes } = input;
        if changes.base_branch != Change::Keep {
            self.ensure_not_started(session_id).await?;
        }
        let title = changes.title.map(|title| Self::validate_title(&title));
        let changes = SessionChanges {
            title: title.transpose()?,
            base_branch: Self::validate_base_branch(changes.base_branch)?,
            ..changes
        };
        let session = self
            .deps
            .update_session
            .execute(UpdateSessionServiceRequest { session_id, changes })
            .await?
            .session;
        Ok(UpdateSessionUseCaseResponse { session })
    }
}

impl UpdateSessionUseCase {
    /// The branch a worktree starts from is picked before the worktree is made.
    async fn ensure_not_started(&self, id: SessionId) -> Result<(), DomainError> {
        let session = self
            .deps
            .get_session
            .execute(GetSessionServiceRequest { id })
            .await?
            .session;
        if session.worktree_path.is_some() || self.deps.runs.get_last(id).await?.is_some() {
            return Err(SessionError::InvalidValue {
                field: "session.base_branch",
                reason: "the session's worktree already exists".into(),
            }
            .into());
        }
        Ok(())
    }

    fn validate_base_branch(base: Change<String>) -> Result<Change<String>, DomainError> {
        base.try_map(|name| {
            BranchName::parse(&name)
                .map(BranchName::into_string)
                .ok_or_else(|| {
                    SessionError::InvalidValue {
                        field: "session.base_branch",
                        reason: format!("`{name}` is not a branch name"),
                    }
                    .into()
                })
        })
    }

    fn validate_title(title: &str) -> Result<String, DomainError> {
        let title = title.trim();
        if title.is_empty() || title.chars().count() > 120 {
            return Err(SessionError::InvalidValue {
                field: "session.title",
                reason: "between 1 and 120 characters".into(),
            }
            .into());
        }
        Ok(title.to_string())
    }
}

#[cfg(test)]
#[path = "update_session_use_case_tests.rs"]
mod tests;

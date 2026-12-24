use crate::request::{CheckSkillNameServiceRequest, GetPluginServiceRequest, UpdateSkillUseCaseRequest};
#[cfg_attr(test, mockall_double::double)]
use crate::services::{CheckSkillNameService, GetPluginService};
use cyrano_domain::ports::EmitEvent;
use cyrano_domain::repositories::PluginRepository;
use cyrano_domain::value_objects::DomainEvent;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`UpdateSkillUseCase`] needs.
pub struct UpdateSkillUseCaseDeps {
    pub get_plugin: Arc<GetPluginService>,
    pub check_name: Arc<CheckSkillNameService>,
    pub plugins: Arc<dyn PluginRepository>,
    pub events: Arc<dyn EmitEvent>,
}

/// Changes what a skill says and when it is used. The files that came with it stay.
pub struct UpdateSkillUseCase {
    deps: UpdateSkillUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl UpdateSkillUseCase {
    pub fn new(deps: UpdateSkillUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self, request: UpdateSkillUseCaseRequest) -> Result<(), DomainError> {
        let id = request.id;
        let before = self
            .deps
            .get_plugin
            .execute(GetPluginServiceRequest { id })
            .await?
            .plugin;
        let skill = before.rewritten_skill(
            &request.name,
            &request.description,
            request.content,
            request.applies,
        )?;
        let name = CheckSkillNameServiceRequest {
            name: &skill.name,
            id,
        };
        self.deps.check_name.execute(name).await?;
        self.deps.plugins.save(&skill).await?;
        self.deps.events.execute(DomainEvent::PluginsUpdated);
        Ok(())
    }
}

#[cfg(test)]
#[path = "update_skill_use_case_tests.rs"]
mod tests;

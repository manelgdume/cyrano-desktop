use crate::request::CheckSkillNameServiceRequest;
use cyrano_domain::exceptions::PluginError;
use cyrano_domain::repositories::PluginRepository;
use cyrano_domain::value_objects::PluginKind;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`CheckSkillNameService`] needs.
pub struct CheckSkillNameServiceDeps {
    pub plugins: Arc<dyn PluginRepository>,
}

/// Refuses a name that another skill has: the agents ask for a skill by its name.
pub struct CheckSkillNameService {
    deps: CheckSkillNameServiceDeps,
}

#[cfg_attr(test, mockall::automock)]
impl CheckSkillNameService {
    pub fn new(deps: CheckSkillNameServiceDeps) -> Self {
        Self { deps }
    }

    pub async fn execute<'a>(&self, request: CheckSkillNameServiceRequest<'a>) -> Result<(), DomainError> {
        let name = request.name.trim().to_lowercase();
        let plugins = self.deps.plugins.list().await?;
        let is_taken = plugins.iter().any(|plugin| {
            plugin.kind() == PluginKind::Skill
                && plugin.id != request.id
                && plugin.name.to_lowercase() == name
        });
        if is_taken {
            return Err(PluginError::InvalidValue {
                field: "plugin.name",
                reason: format!("there is already a skill called {}", request.name.trim()),
            }
            .into());
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "check_skill_name_service_tests.rs"]
mod tests;

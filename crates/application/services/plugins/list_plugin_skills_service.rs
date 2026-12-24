#[cfg_attr(test, mockall_double::double)]
use crate::services::ListActivePluginsService;
use async_trait::async_trait;
use cyrano_domain::entities::Skill;
use cyrano_domain::ports::ListSkills;
use cyrano_domain::value_objects::PluginSpec;
use std::sync::Arc;

/// What [`ListPluginSkillsService`] needs.
pub struct ListPluginSkillsServiceDeps {
    pub active: Arc<ListActivePluginsService>,
}

/// The skill plugins that are on.
pub struct ListPluginSkillsService {
    deps: ListPluginSkillsServiceDeps,
}

impl ListPluginSkillsService {
    pub fn new(deps: ListPluginSkillsServiceDeps) -> Self {
        Self { deps }
    }
}

#[async_trait]
impl ListSkills for ListPluginSkillsService {
    async fn execute(&self) -> Vec<Skill> {
        self.deps
            .active
            .execute()
            .await
            .map(|response| response.plugins)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|plugin| match plugin.spec {
                PluginSpec::Skill {
                    content,
                    applies,
                    files,
                } => Some(Skill {
                    id: plugin.id,
                    name: plugin.name,
                    description: plugin.description,
                    content,
                    applies,
                    files,
                }),
                _ => None,
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "list_plugin_skills_service_tests.rs"]
mod tests;

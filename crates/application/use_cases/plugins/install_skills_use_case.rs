use crate::request::{CheckSkillNameServiceRequest, InstallSkillsUseCaseRequest};
#[cfg_attr(test, mockall_double::double)]
use crate::services::CheckSkillNameService;
use cyrano_domain::entities::{Plugin, PluginId, SkillPackage};
use cyrano_domain::exceptions::PluginError;
use cyrano_domain::ports::{
    CurrentTime, DeleteSkillFiles, EmitEvent, GenerateId, ReadSkillPackages, SaveSkillFiles,
};
use cyrano_domain::repositories::PluginRepository;
use cyrano_domain::value_objects::{DomainEvent, PluginSpec, SkillSource, SkillUse};
use cyrano_shared::errors::{DomainError, OrLog};
use std::sync::Arc;

/// What [`InstallSkillsUseCase`] needs.
pub struct InstallSkillsUseCaseDeps {
    pub packages: Arc<dyn ReadSkillPackages>,
    pub check_name: Arc<CheckSkillNameService>,
    pub save_files: Arc<dyn SaveSkillFiles>,
    pub delete_files: Arc<dyn DeleteSkillFiles>,
    pub plugins: Arc<dyn PluginRepository>,
    pub events: Arc<dyn EmitEvent>,
    pub ids: Arc<dyn GenerateId>,
    pub clock: Arc<dyn CurrentTime>,
}

/// Installs skills of a repository or a folder, with their files. One that is installed already
/// is brought up to date, and stays on or off.
pub struct InstallSkillsUseCase {
    deps: InstallSkillsUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl InstallSkillsUseCase {
    pub fn new(deps: InstallSkillsUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(&self, request: InstallSkillsUseCaseRequest) -> Result<(), DomainError> {
        let source = SkillSource::parse(&request.source)?;
        let packages = self.deps.packages.execute(&source).await?;
        let installed = self.deps.plugins.list().await?;
        // They are all checked before the first one is installed.
        let mut skills = Vec::new();
        for path in &request.paths {
            let package = packages
                .iter()
                .find(|package| package.path == *path)
                .ok_or_else(|| PluginError::NotFound(path.clone()))?;
            let skill = self.plugin_of(package, source.id_of(path), &installed)?;
            let name = CheckSkillNameServiceRequest {
                name: &skill.name,
                id: skill.id,
            };
            self.deps.check_name.execute(name).await?;
            skills.push((skill, package));
        }
        let result = self.save_all(&skills, &installed).await;
        // If one failed, those before it are there.
        self.deps.events.execute(DomainEvent::PluginsUpdated);
        result
    }
}

impl InstallSkillsUseCase {
    fn plugin_of(
        &self,
        package: &SkillPackage,
        source: String,
        installed: &[Plugin],
    ) -> Result<Plugin, PluginError> {
        let before = installed
            .iter()
            .find(|plugin| plugin.source.as_ref() == Some(&source));
        let applies = match before.map(|plugin| &plugin.spec) {
            Some(PluginSpec::Skill { applies, .. }) => *applies,
            _ => SkillUse::WhenRelevant,
        };
        let spec = PluginSpec::Skill {
            content: package.content.clone(),
            applies,
            files: package.files.iter().map(|file| file.path.clone()).collect(),
        };
        let id = before.map_or_else(|| PluginId(self.deps.ids.execute()), |plugin| plugin.id);
        let now = self.deps.clock.execute();
        let plugin = Plugin::new(id, &package.name, &package.description, spec, Some(source), now)?;
        Ok(Plugin {
            enabled: before.is_none_or(|plugin| plugin.enabled),
            created_at: before.map_or(now, |plugin| plugin.created_at),
            ..plugin
        })
    }

    async fn save_all(
        &self,
        skills: &[(Plugin, &SkillPackage)],
        installed: &[Plugin],
    ) -> Result<(), DomainError> {
        for (skill, package) in skills {
            self.deps.save_files.execute(skill.id, &package.files).await?;
            if let Err(error) = self.deps.plugins.save(skill).await {
                let is_new = installed.iter().all(|plugin| plugin.id != skill.id);
                if is_new {
                    let deleted = self.deps.delete_files.execute(skill.id).await;
                    deleted.or_log("delete the files of a skill that was not installed");
                }
                return Err(error.into());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "install_skills_use_case_tests.rs"]
mod tests;

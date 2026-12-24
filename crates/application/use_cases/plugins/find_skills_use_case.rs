use crate::request::FindSkillsUseCaseRequest;
use crate::response::{FindSkillsUseCaseResponse, FoundSkill};
use cyrano_domain::ports::ReadSkillPackages;
use cyrano_domain::value_objects::SkillSource;
use cyrano_shared::errors::DomainError;
use std::sync::Arc;

/// What [`FindSkillsUseCase`] needs.
pub struct FindSkillsUseCaseDeps {
    pub packages: Arc<dyn ReadSkillPackages>,
}

/// The skills that a repository or a folder has, to choose which to install.
pub struct FindSkillsUseCase {
    deps: FindSkillsUseCaseDeps,
}

#[cfg_attr(feature = "mocks", mockall::automock)]
impl FindSkillsUseCase {
    pub fn new(deps: FindSkillsUseCaseDeps) -> Self {
        Self { deps }
    }

    pub async fn execute(
        &self,
        request: FindSkillsUseCaseRequest,
    ) -> Result<FindSkillsUseCaseResponse, DomainError> {
        let source = SkillSource::parse(&request.source)?;
        let packages = self.deps.packages.execute(&source).await?;
        let skills = packages.into_iter().map(|package| FoundSkill {
            id: source.id_of(&package.path),
            package,
        });
        Ok(FindSkillsUseCaseResponse {
            skills: skills.collect(),
        })
    }
}

#[cfg(test)]
#[path = "find_skills_use_case_tests.rs"]
mod tests;
